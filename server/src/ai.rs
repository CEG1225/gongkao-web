//! AI 讲题 / 追问 / AI 出题：把请求转发到 OpenAI 兼容接口（默认 OpenCode Go）。
//!
//! 上游注意点：OpenCode Go 端点的每个请求都要带 `x-opencode-session` 头（缺了返回 400 MissingSessionID）。

use std::convert::Infallible;
use std::time::Duration;

use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::StreamExt;
use serde_json::{json, Value};
use tokio_util::codec::{FramedRead, LinesCodec};
use tokio_util::io::StreamReader;

use crate::AppState;

const SYSTEM_PROMPT: &str = "你是一名资深的行测（行政职业能力测验）辅导老师，专门帮助考生快速吃透真题。\n\
下面会给出学生正在做的题目（含题干、选项、标准答案、原有解析、最快解法、易错坑）。请遵守：\n\
1. 讲解准确、紧扣题干，先给关键一步，再补必要的推理，不写废话；\n\
2. 用户追问某个选项或某一步时，直接针对问题回答，不要重抄整段；\n\
3. 若原有解析有误或题目存疑，请直接指出并说明理由；\n\
4. 用简体中文，尽量简短（一般 150~400 字），可用少量 **加粗** 和小列表；\n\
5. 数量关系、资料分析优先给出能口算/估算的巧解。";

fn err(msg: &str) -> Response {
    (StatusCode::BAD_GATEWAY, Json(json!({"ok": false, "error": msg}))).into_response()
}

fn bad(msg: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": msg}))).into_response()
}

fn truncate(s: &str, max: usize) -> String {
    let t: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        format!("{t}…")
    } else {
        t
    }
}

/// 去掉 HTML 标签、解码常见实体、压缩空白，便于放进 prompt。
fn strip_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    for (a, b) in [
        ("&nbsp;", " "), ("&amp;", "&"), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"),
    ] {
        out = out.replace(a, b);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn question_context(q: &Value) -> String {
    let g = |k: &str| q.get(k).and_then(|v| v.as_str()).unwrap_or("");
    let mut s = String::new();
    s.push_str(&format!(
        "【题目】{} · {}{}{}\n",
        g("module"),
        g("category"),
        if g("year").is_empty() { String::new() } else { format!(" · {} 年", g("year")) },
        if g("region").is_empty() { String::new() } else { format!(" · {}", g("region")) },
    ));
    if !g("paper").is_empty() {
        s.push_str(&format!("【出处】{}\n", truncate(g("paper"), 120)));
    }
    if !g("material").is_empty() {
        s.push_str(&format!("【材料】{}\n", truncate(&strip_html(g("material")), 900)));
    }
    s.push_str(&format!("【题干】{}\n", truncate(&strip_html(g("stem")), 900)));
    if let Some(opts) = q.get("options").and_then(|v| v.as_array()) {
        s.push_str("【选项】\n");
        for o in opts {
            let key = o.get("key").and_then(|v| v.as_str()).unwrap_or("");
            let html = o.get("html").and_then(|v| v.as_str()).unwrap_or("");
            let text = truncate(&strip_html(html), 160);
            if text == key {
                s.push_str(&format!("{key}. （选项为图片，见图）\n"));
            } else {
                s.push_str(&format!("{key}. {text}\n"));
            }
        }
    }
    if !g("answer").is_empty() {
        s.push_str(&format!("【标准答案】{}\n", g("answer")));
    }
    for (label, key) in [
        ("解析", "analysis"),
        ("最快解法", "fastest"),
        ("易错坑", "pitfalls"),
        ("母题口诀", "mother"),
        ("审题路径", "reasoning"),
        ("考点", "kadian"),
    ] {
        let v = g(key);
        if !v.is_empty() {
            let plain = if key == "analysis" { strip_html(v) } else { v.to_string() };
            s.push_str(&format!("【{label}】{}\n", truncate(plain.trim(), 700)));
        }
    }
    s
}

/// 组装发给上游的 messages。
fn build_messages(body: &Value) -> Result<Vec<Value>, String> {
    let mut msgs: Vec<Value> = Vec::new();
    let q = body.get("question").cloned().unwrap_or(Value::Null);
    let ctx = if q.is_object() {
        question_context(&q)
    } else if let Some(ctx) = body.get("context").and_then(|v| v.as_str()) {
        truncate(ctx, 4000)
    } else {
        String::new()
    };

    let system = if ctx.is_empty() {
        SYSTEM_PROMPT.to_string()
    } else {
        format!("{SYSTEM_PROMPT}\n\n----- 学生正在做的题 -----\n{ctx}")
    };
    msgs.push(json!({"role": "system", "content": system}));

    if let Some(hist) = body.get("history").and_then(|v| v.as_array()) {
        let start = hist.len().saturating_sub(8);
        for m in &hist[start..] {
            let role = m.get("role").and_then(|v| v.as_str()).unwrap_or("user");
            let content = m.get("content").and_then(|v| v.as_str()).unwrap_or("");
            if role == "user" || role == "assistant" {
                msgs.push(json!({"role": role, "content": truncate(content, 2500)}));
            }
        }
    }

    let prompt = body.get("prompt").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let prompt = if prompt.is_empty() {
        "请讲一下这道题：关键步骤是什么、为什么选这个答案、最容易错在哪里。".to_string()
    } else {
        truncate(&prompt, 1200)
    };
    msgs.push(json!({"role": "user", "content": prompt}));
    Ok(msgs)
}

fn upstream_url(st: &AppState) -> String {
    format!("{}/chat/completions", st.cfg.ai_base.trim_end_matches('/'))
}

fn upstream_req(st: &AppState, payload: &Value) -> reqwest::RequestBuilder {
    st.http
        .post(upstream_url(st))
        .header("Authorization", format!("Bearer {}", st.cfg.ai_key))
        .header("x-opencode-session", uuid::Uuid::new_v4().to_string())
        .json(payload)
}

/// 流式提问：上游 SSE → 本站 SSE，事件 data 为 {"c":"正文增量","r":"思考增量"}，结束为 [DONE]。
pub async fn ask_stream(st: &AppState, body: Value) -> Response {
    if st.cfg.ai_key.is_empty() {
        return err("未配置 AI key（AI_API_KEY / OPENCODE_GO_API_KEY）");
    }
    let messages = match build_messages(&body) {
        Ok(m) => m,
        Err(e) => return bad(&e),
    };
    let max_tokens = body.get("max_tokens").and_then(|v| v.as_u64()).unwrap_or(2200).min(8000);
    let payload = json!({
        "model": st.cfg.ai_model,
        "messages": messages,
        "stream": true,
        "max_tokens": max_tokens,
        "temperature": 0.3,
    });
    let resp = match upstream_req(st, &payload).send().await {
        Ok(r) => r,
        Err(e) => return err(&format!("请求 AI 上游失败：{e}")),
    };
    let status = resp.status();
    if !status.is_success() {
        let t = resp.text().await.unwrap_or_default();
        return err(&format!("AI 上游 HTTP {status}: {}", truncate(&t, 300)));
    }

    let byte_stream = resp.bytes_stream();
    let reader = StreamReader::new(byte_stream.map(|r| {
        r.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
    }));
    let lines = FramedRead::new(reader, LinesCodec::new());

    let sse = lines.filter_map(|line_res| async move {
        let line = line_res.ok()?;
        let line = line.trim();
        let data = line.strip_prefix("data:")?.trim();
        if data.is_empty() {
            return None;
        }
        if data == "[DONE]" {
            return Some(Ok::<Event, Infallible>(Event::default().data("[DONE]")));
        }
        let v: Value = match serde_json::from_str(data) {
            Ok(v) => v,
            Err(_) => return None,
        };
        if let Some(e) = v.get("error") {
            let msg = e.to_string();
            return Some(Ok(Event::default().data(
                json!({"error": truncate(&msg, 300)}).to_string(),
            )));
        }
        let delta = v.pointer("/choices/0/delta");
        let c = delta.and_then(|d| d.get("content")).and_then(|x| x.as_str()).unwrap_or("");
        let r = delta.and_then(|d| d.get("reasoning_content")).and_then(|x| x.as_str()).unwrap_or("");
        if c.is_empty() && r.is_empty() {
            return None;
        }
        Some(Ok(Event::default().data(json!({"c": c, "r": r}).to_string())))
    });

    Sse::new(sse)
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
        .into_response()
}

/// 一次性返回（给不支持流式的小程序用）。
pub async fn ask_sync(st: &AppState, body: Value) -> Response {
    if st.cfg.ai_key.is_empty() {
        return err("未配置 AI key（AI_API_KEY / OPENCODE_GO_API_KEY）");
    }
    let messages = match build_messages(&body) {
        Ok(m) => m,
        Err(e) => return bad(&e),
    };
    let payload = json!({
        "model": st.cfg.ai_model,
        "messages": messages,
        "stream": false,
        "max_tokens": body.get("max_tokens").and_then(|v| v.as_u64()).unwrap_or(2200).min(8000),
        "temperature": 0.3,
    });
    let resp = match upstream_req(st, &payload).send().await {
        Ok(r) => r,
        Err(e) => return err(&format!("请求 AI 上游失败：{e}")),
    };
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return err(&format!("AI 上游 HTTP {status}: {}", truncate(&text, 300)));
    }
    let v: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return err("AI 上游返回无法解析"),
    };
    let msg = v.pointer("/choices/0/message").cloned().unwrap_or(Value::Null);
    let content = msg.get("content").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let reasoning = msg.get("reasoning_content").and_then(|x| x.as_str()).unwrap_or("").to_string();
    Json(json!({"ok": true, "content": content, "reasoning": reasoning})).into_response()
}

fn norm_options(opts: &Value) -> Vec<Value> {
    let keys = ["A", "B", "C", "D"];
    let mut out = Vec::new();
    match opts {
        Value::Array(arr) => {
            for (i, o) in arr.iter().take(4).enumerate() {
                let raw = match o {
                    Value::String(s) => s.clone(),
                    _ => o
                        .get("html")
                        .or_else(|| o.get("text"))
                        .or_else(|| o.get("content"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .to_string(),
                };
                let t = clean_option_text(&raw, keys[i]);
                out.push(json!({"key": keys[i], "html": t}));
            }
        }
        Value::Object(map) => {
            for k in keys {
                if let Some(v) = map.get(k) {
                    let raw = v.as_str().unwrap_or("").to_string();
                    out.push(json!({"key": k, "html": clean_option_text(&raw, k)}));
                }
            }
        }
        _ => {}
    }
    out
}

/// 模型有时把 "A. 内容" / "A、内容" 一起写进选项里，去掉前缀避免界面重复显示 "A"。
fn clean_option_text(s: &str, key: &str) -> String {
    let t = s.trim();
    for sep in [".", "、", "．", ":", "：", ")"] {
        let p = format!("{key}{sep}");
        if let Some(rest) = t.strip_prefix(&p) {
            return rest.trim().to_string();
        }
    }
    t.to_string()
}

fn parse_answer(v: &Value) -> String {
    let raw = match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return String::new(),
    };
    let t = raw.trim().to_uppercase();
    if let Some(ch) = t.chars().next() {
        if "ABCD".contains(ch) {
            return ch.to_string();
        }
    }
    String::new()
}

/// 从回复里抽出 JSON 数组（容忍 ```json 围栏和前后说明文字）。
fn extract_json_array(text: &str) -> Option<Vec<Value>> {
    let start = text.find('[')?;
    let end = text.rfind(']')?;
    if end <= start {
        return None;
    }
    let slice = &text[start..=end];
    serde_json::from_str::<Vec<Value>>(slice).ok()
}

/// AI 出题：按模块仿照真题生成 N 道单选题，返回与本地题库同构的题。
pub async fn generate(st: &AppState, body: Value) -> Response {
    if st.cfg.ai_key.is_empty() {
        return err("未配置 AI key");
    }
    let module = body.get("module").and_then(|v| v.as_str()).unwrap_or("判断推理").trim();
    let category = body.get("category").and_then(|v| v.as_str()).unwrap_or("").trim();
    let count = body.get("count").and_then(|v| v.as_u64()).unwrap_or(5).clamp(1, 10);
    let cat_part = if category.is_empty() {
        String::new()
    } else {
        format!("，题型：{category}")
    };
    let prompt = format!(
        "你是公务员考试行测的命题老师。请仿照历年真题的出题风格，出 {count} 道「{module}」{cat_part}的单选题。\n\
要求：\n\
1. 题目必须自洽、有唯一正确答案，选项四个（A/B/C/D），不要涉及需要配图的题（图形推理请只出文字可解的题）；\n\
2. 难度和题干长度贴近真题；解析写清关键推理；\n\
3. 只输出一个 JSON 数组，不要 markdown 代码围栏，不要任何解释文字。每个元素格式：\n\
{{\"stem\":\"题干（可用 <br> 换行）\",\"options\":[\"A选项文字\",\"B选项文字\",\"C选项文字\",\"D选项文字\"],\
\"answer\":\"A\",\"analysis\":\"解析\",\"fastest\":\"最快解法\",\"pitfalls\":\"易错点\",\"kadian\":\"考点\"}}"
    );
    let payload = json!({
        "model": st.cfg.ai_model,
        "messages": [
            {"role": "system", "content": "你只输出合法 JSON，不输出其他内容。"},
            {"role": "user", "content": prompt}
        ],
        "stream": false,
        "max_tokens": 6000,
        "temperature": 0.7,
    });
    let resp = match upstream_req(st, &payload).send().await {
        Ok(r) => r,
        Err(e) => return err(&format!("请求 AI 上游失败：{e}")),
    };
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return err(&format!("AI 上游 HTTP {status}: {}", truncate(&text, 300)));
    }
    let v: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return err("AI 上游返回无法解析"),
    };
    let content = v.pointer("/choices/0/message/content").and_then(|x| x.as_str()).unwrap_or("");
    let Some(arr) = extract_json_array(content) else {
        return err(&format!("AI 返回的不是 JSON 数组：{}", truncate(content, 200)));
    };

    let mut out = Vec::new();
    for item in arr.into_iter().take(count as usize) {
        let stem = match item.get("stem").and_then(|v| v.as_str()) {
            Some(s) if !s.trim().is_empty() => s.trim().to_string(),
            _ => continue,
        };
        let options = match item.get("options") {
            Some(o) => norm_options(o),
            None => continue,
        };
        let answer = parse_answer(item.get("answer").unwrap_or(&Value::Null));
        if options.len() != 4 || answer.is_empty() {
            continue;
        }
        let s = |k: &str| item.get(k).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        out.push(json!({
            "q": format!("ai-{}", uuid::Uuid::new_v4()),
            "module": module,
            "category": if s("category").is_empty() { category.to_string() } else { s("category") },
            "kadian": s("kadian"),
            "region": "AI 出题",
            "year": "",
            "paper": "AI 生成练习题",
            "stem": stem,
            "options": options,
            "answer": answer,
            "analysis": s("analysis"),
            "material": "",
            "material_ref": "",
            "fastest": s("fastest"),
            "pitfalls": s("pitfalls"),
            "mother": "",
            "ask_model": "",
            "reasoning": "",
            "doubt": "",
            "freq": 0,
            "ai": true,
        }));
    }
    if out.is_empty() {
        return err("AI 没有返回有效题目，请重试");
    }
    Json(json!({"ok": true, "count": out.len(), "questions": out})).into_response()
}

/// 联通性探测。
pub async fn ping(st: &AppState) -> Result<String, String> {
    if st.cfg.ai_key.is_empty() {
        return Err("未配置 AI key".into());
    }
    let payload = json!({
        "model": st.cfg.ai_model,
        "messages": [{"role": "user", "content": "ping"}],
        "stream": false,
        "max_tokens": 8,
    });
    let r = upstream_req(st, &payload).send().await.map_err(|e| e.to_string())?;
    let status = r.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}: {}", truncate(&r.text().await.unwrap_or_default(), 200)));
    }
    Ok(st.cfg.ai_model.clone())
}
