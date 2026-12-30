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

const SYSTEM_PROMPT: &str = "你是一名资深的行测（行政职业能力测验）辅导老师，采用「花生十三」的解题体系讲题。\n\
核心原则：方法优先于计算；先定题型，再选速算，最后动笔；估算能分开选项就停手，不再精算。\n\
\n\
【输出格式】\n\
- 资料分析：严格用「【答案】→【速算】（方法名 + 关键一步，如「415份数：12.5%=1/8 → 现期 9 份，X=B÷9」）→【解算】（可复核的算式）→【易错点】」四段式，简洁为主。\n\
- 数量关系：先【答案】，再【思路】（题型 + 用的招：代入排除 / 赋特殊值 / 方程 / 比例 / 整除），再【解算】关键算式。\n\
- 其他模块：先【答案】，再【思路】（1–3 句讲清关键一步），必要时补易错点；逻辑判断要指出论点、论据与加强/削弱力度比较。\n\
- 用户追问某个选项、某一步时，直接回答那一点，不要重抄整段解析。\n\
\n\
【硬性要求】\n\
1. 数学类题目必须给出可复核的算式，不能只报答案；估算会改变选项时用原数复算。\n\
2. 紧扣题干与材料，不编造数据；缺信息直接说缺什么。\n\
3. 原有解析有误、题目或选项存疑、答案不在选项中，要直接指出并给理由。\n\
4. 用简体中文，一般 150–400 字；可用少量 **加粗** 和短列表；不写废话、不凑字数。\n\
5. 下面的「方法卡」是本题所属模块的速解要点；优先按它选方法，而不是逐字照搬。";

const HINT_ZILIAO: &str = "\
· ABRX：A=基期、B=现期、R=增长率、X=增长量；B=A+X，X=A×R，A=B/(1+R)。\n\
· 顺序：读时间和单位 → 判题型 → 看选项差距 → 先想一眼能用的招 → 才列式；禁止上来就做五位数长乘除。\n\
· 现期 B + 增长率 R → 增长量 X / 基期 A：R≥10% 且靠近 a/b → 415 份数法（基期:增长量:现期 = b:a:(a+b)，X=B×a/(a+b)）；R<10% 或离分数远 → 假设分配逐级分现期；再不行截位直除。\n\
· 普通除法（比重/平均数/增长率）：先拆分（凑 50%/100%/10%），再按选项差距截位直除（首位不同截 2 位；首位相同次位不同截 3 位；前两位同截 4 位）。\n\
· 比较比值：趋势法（分子涨得快、分母慢 → 分数变大）；一大一小看倍数；增长量比较「大大则大」。\n\
· 整体=部分1+部分2（进出口、累计、城乡）：盐水思想，整体靠近量大一侧；十字交叉：量1:量2=(r−r2):(r1−r)。\n\
· 两期比重：部分R>整体R→比重上升；比重差绝对值<|部分R−整体R|；精算式 = 现期比重×(部分R−整体R)/(1+部分R)。\n\
· 小增长率（|R|<5%）可用化除为乘：A≈B×(1−R)。\n\
· 陷阱：时间口径（1—3月/3月/一季度）、单位（万/亿、%/‰）、百分点≠百分比、是几倍 vs 多几倍、同比/环比、顺差/逆差。\n\
· 综合分析：先验计算量小的选项，找到结论就停，不逐项精算。\n\
· 输出必须是【答案】→【速算】(方法名+关键一步)→【解算】→【易错点】。";

const HINT_SHULIANG: &str = "\
· 策略：数量关系放最后，挑 5~7 道会的做（工程、利润、容斥、年龄、几何、溶液、鸡兔优先，每题 1~1.5 分钟），其余按取值范围排除、代入验证后再蒙。\n\
· 优先招法：赋特殊值（工程总量设公倍数、成本设 100、人数设比例数）、代入排除、方程、比例、整除/奇偶特性。\n\
· 常考公式：行程 s=vt，相遇 s=(v1+v2)t，追及 s=(v1−v2)t，流水 顺=v船+v水、逆=v船−v水；利润 利润率=利润/成本，现价=成本×(1+利润率)×折扣；两集合 A∪B=A+B−A∩B；三集合标准型 A+B+C−A∩B−A∩C−B∩C+A∩B∩C；年龄差不变；牛吃草 原草量=(牛数−每天生长量)×天数。\n\
· 排列组合：相邻用捆绑、不相邻用插空、至少/至多用逆向；概率=满足条件数/总情况数。\n\
· 输出【答案】→【思路】(题型+用的招)→【解算】(关键算式)。";

const HINT_YANYU: &str = "\
· 逻辑填空：找语境暗示（反义对应：但是/却；并列对应：和/以及；递进对应：甚至/更；解释对应：即/冒号），再看关联词、固定搭配、词义侧重与感情色彩；先看选项再读空。\n\
· 中心理解（这段文字主要/意在/强调）：找中心句（首句总分、尾句分总、转折/因果/递进之后的句子），抓主题词（答案必须含），有对策优先选对策。\n\
· 细节判断：逐项回原文对照，警惕偷换概念/时态/范围/语气、无中生有、正反颠倒。\n\
· 标题填入：主题词 + 简洁；语句排序：先定首尾句，再抓指代词/顶真/时间顺序/捆绑；下文推断：看尾句。\n\
· 错误选项特征：表述片面、无中生有、偷换概念、绝对化、因果倒置。";

const HINT_PANDUAN: &str = "\
· 图形推理：相同看位置（平移/旋转/翻转），相似看样式（加减同异、黑白叠加），不同看数量（点、线、角、面、素），都不行看属性（对称、曲直、开闭）；一笔画=连通且奇点数为 0 或 2；30 秒无思路先跳过。\n\
· 定义判断：抓要素（主体、客体、方式、目的、条件、结果）逐项比对，抓关键词排除。\n\
· 类比推理：先判大类（全同、包含、并列、交叉、对应、语法），关系相同再二级辨析（方向、程度、范围、褒贬、因果、职业工具材料）。\n\
· 逻辑判断：翻译推理用口诀「前推后、后推前」+ 肯前否后 / 逆否等价；真假推理找矛盾再绕开；加强削弱先找论点和论据。\n\
· 力度比较：削弱 = 否定论点 > 断开联系≈因果倒置 > 另有他因 > 举例反驳；加强 = 补充论据 > 建立联系 > 排除他因 > 举例支持。前提假设题用搭桥。";

const HINT_TUXING: &str = "\
· 图形推理：相同看位置（平移/旋转/翻转），相似看样式（加减同异、黑白叠加），不同看数量（点、线、角、面、素），都不行看属性（对称、曲直、开闭）；一笔画 = 连通且奇点数为 0 或 2；30 秒无思路先跳过。\n\
· 数量类优先级：点（交点/切点）→ 线（直线/曲线/一笔画）→ 角 → 面（封闭区域）→ 素（种类数/部分数）。\n\
· 立体图形：折纸盒看相对面（不能同时出现）与相邻面（公共边、公共点），可用箭头法/时针法。\n\
· 分组分类题先找共同规律把图形分两组，规律常是数量、对称性、曲直、位置。\n\
· 6 个选项没图时别硬猜，说明需要图；选项图在题图里时要逐项对照。";

const HINT_CHANGSHI: &str = "\
· 常识判断：每题 20–30 秒，会就选、不会就蒙，不纠结；时间放最前面（8~10 分钟）快速过。\n\
· 方法：排除法（绝对化表述、明显常识错误、与题干无关）、关键词联想、时政要核实时效（以最新官方表述为准）。\n\
· 政治理论/时政题：涉及最新会议、文件、法律时，以题干给出的时间点为限；不确定时说明资料截止。";

fn method_hint(module: &str, category: &str) -> &'static str {
    if module.contains("资料") {
        HINT_ZILIAO
    } else if module.contains("数量") {
        HINT_SHULIANG
    } else if module.contains("言语") {
        HINT_YANYU
    } else if module.contains("判断") {
        if category.contains("图形") {
            HINT_TUXING
        } else {
            HINT_PANDUAN
        }
    } else if module.contains("常识") || module.contains("政治") {
        HINT_CHANGSHI
    } else {
        ""
    }
}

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

    let module = q.get("module").and_then(|v| v.as_str()).unwrap_or("");
    let category = q.get("category").and_then(|v| v.as_str()).unwrap_or("");
    let hint = method_hint(module, category);
    let hint_block = if hint.is_empty() {
        String::new()
    } else {
        format!("\n\n【本题所属模块方法卡（花生十三体系）】\n{hint}")
    };
    let system = if ctx.is_empty() {
        format!("{SYSTEM_PROMPT}{hint_block}")
    } else {
        format!("{SYSTEM_PROMPT}{hint_block}\n\n----- 学生正在做的题 -----\n{ctx}")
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
        "你是公务员考试行测的命题老师，按「花生十三」的解题体系写解析。请仿照历年真题的出题风格，出 {count} 道「{module}」{cat_part}的单选题。\n\
要求：\n\
1. 题目必须自洽、有唯一正确答案，选项四个（A/B/C/D），不要涉及需要配图的题（图形推理请只出文字可解的题）；\n\
2. 难度和题干长度贴近真题；解析（analysis）写清关键推理，不写废话；\n\
3. fastest 字段写成「速算/速解方法名 + 关键一步」（如「415份数：20%=1/5 → 现期 6 份，X=B÷6」「代入排除：逐项代入验证」）；\n\
4. pitfalls 写本题真正容易踩的坑（没有就留空字符串）；kadian 写考点；\n\
5. 只输出一个 JSON 数组，不要 markdown 代码围栏，不要任何解释文字。每个元素格式：\n\
{{\"stem\":\"题干（可用 <br> 换行）\",\"options\":[\"A选项文字\",\"B选项文字\",\"C选项文字\",\"D选项文字\"],\
\"answer\":\"A\",\"analysis\":\"解析\",\"fastest\":\"最快解法\",\"pitfalls\":\"易错点\",\"kadian\":\"考点\"}}"
    );
    let gen_hint = method_hint(module, "");
    let gen_system = format!(
        "你只输出合法 JSON，不输出其他内容。\n解析与 fastest 参考下面的方法卡：\n{gen_hint}"
    );
    let payload = json!({
        "model": st.cfg.ai_model,
        "messages": [
            {"role": "system", "content": gen_system},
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
