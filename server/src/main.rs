//! 公考栈后端（Rust / axum）
//!
//! 提供：
//! - 题库 JSON 与图片静态服务（/data /images，复用仓库里生成的 data/ images/）
//! - 每日职测模拟卷：/api/papers 列出 sd-zhi-ce 输出目录的 PDF，/api/papers/{name} 下载
//! - 招考资讯：/api/news → data/announcements.json
//! - AI 讲题 / 追问：/api/ai/ask（SSE 流式）、/api/ai/ask_sync（一次性 JSON，小程序用）
//! - AI 出题：/api/ai/generate
//! - H5 前端静态托管（frontend/dist/build/h5）

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::extract::{Path as AxPath, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

mod ai;

#[derive(Clone)]
pub struct Config {
    pub bind: String,
    pub data_dir: PathBuf,
    pub images_dir: PathBuf,
    pub dist_dir: PathBuf,
    pub papers_dir: PathBuf,
    pub methods_dir: PathBuf,
    pub ai_base: String,
    pub ai_key: String,
    pub ai_model: String,
}

pub struct AppState {
    pub cfg: Config,
    pub http: reqwest::Client,
}

fn load_env_file(path: &str) {
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim();
                let v = v.trim().trim_matches('"').trim_matches('\'');
                if !k.is_empty() && std::env::var(k).is_err() {
                    std::env::set_var(k, v);
                }
            }
        }
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn cfg() -> Config {
    let base = env_or("GONGKAO_ROOT", "/root/projects/gongkao-web");
    let base = PathBuf::from(base);
    Config {
        bind: env_or("BIND_ADDR", "0.0.0.0:8096"),
        data_dir: env_or("DATA_DIR", &base.join("data").to_string_lossy()).into(),
        images_dir: env_or("IMAGES_DIR", &base.join("images").to_string_lossy()).into(),
        dist_dir: env_or("FRONTEND_DIST", &base.join("frontend/dist/build/h5").to_string_lossy()).into(),
        papers_dir: env_or("PAPERS_DIR", "/root/projects/sd-zhi-ce/output").into(),
        methods_dir: env_or("METHODS_DIR", &base.join("methods").to_string_lossy()).into(),
        ai_base: env_or("AI_BASE_URL", "https://opencode.ai/inference/go/openai/v1"),
        ai_key: {
            let k = env_or("AI_API_KEY", "");
            if k.is_empty() { env_or("OPENCODE_GO_API_KEY", "") } else { k }
        },
        ai_model: env_or("AI_MODEL", "deepseek-v4.1-flash"),
    }
}

fn json_bytes(bytes: Vec<u8>) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        bytes,
    )
        .into_response()
}

async fn read_json(path: &Path) -> Response {
    match tokio::fs::read(path).await {
        Ok(b) => json_bytes(b),
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "not found", "path": path.file_name().map(|s| s.to_string_lossy().to_string())})),
        )
            .into_response(),
    }
}

fn bad_request(msg: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({"error": msg}))).into_response()
}

fn safe_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

// ---------------- 基础接口 ----------------

async fn health() -> Json<Value> {
    Json(json!({"ok": true, "service": "gongkao-server", "version": env!("CARGO_PKG_VERSION")}))
}

async fn get_meta(State(st): State<Arc<AppState>>) -> Response {
    read_json(&st.cfg.data_dir.join("meta.json")).await
}

async fn get_module(State(st): State<Arc<AppState>>, AxPath(slug): AxPath<String>) -> Response {
    if !safe_slug(&slug) {
        return bad_request("bad slug");
    }
    read_json(&st.cfg.data_dir.join("modules").join(format!("{slug}.json"))).await
}

async fn get_block(
    State(st): State<Arc<AppState>>,
    AxPath((slug, block)): AxPath<(String, u32)>,
) -> Response {
    if !safe_slug(&slug) || block > 5000 {
        return bad_request("bad params");
    }
    read_json(&st.cfg.data_dir.join("q").join(&slug).join(format!("{block}.json"))).await
}

async fn get_news(State(st): State<Arc<AppState>>) -> Response {
    read_json(&st.cfg.data_dir.join("announcements.json")).await
}

// ---------------- 方法库（花生十三体系 markdown） ----------------

const METHOD_GROUPS: &[(&str, &str)] = &[
    ("ziliao-fenxi", "资料分析"),
    ("ziliao-susuan", "资料分析"),
    ("ziliao-zonghe", "资料分析"),
    ("shuliang-guanxi", "数量关系"),
    ("shuliang-gongshi", "数量关系"),
    ("yanyu-lianjie", "言语理解"),
    ("yanyu-ciyu", "言语理解"),
    ("yanyu-zhuanxiang", "言语理解"),
    ("panduan-tuili", "判断推理"),
    ("panduan-guilv", "判断推理"),
    ("panduan-tuxing", "判断推理"),
    ("changshi-panduan", "常识判断"),
    ("shizheng-redian", "常识判断"),
    ("shenlun", "申论"),
    ("shenlun-biaoda", "申论"),
    ("shenlun-sucai", "申论"),
    ("strategy", "策略与复盘"),
    ("beikao-jihua", "策略与复盘"),
    ("cuoti-muban", "策略与复盘"),
    ("zhenti-shili", "教学示例"),
];

fn method_group(slug: &str) -> &'static str {
    METHOD_GROUPS.iter().find(|(s, _)| *s == slug).map(|(_, g)| *g).unwrap_or("其他")
}

fn method_order(slug: &str) -> usize {
    METHOD_GROUPS.iter().position(|(s, _)| *s == slug).unwrap_or(99)
}

fn md_title(content: &str, fallback: &str) -> String {
    content
        .lines()
        .find(|l| l.starts_with("# "))
        .map(|l| l.trim_start_matches("# ").trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

async fn list_methods(State(st): State<Arc<AppState>>) -> Json<Value> {
    let mut docs: Vec<Value> = Vec::new();
    if let Ok(mut rd) = tokio::fs::read_dir(&st.cfg.methods_dir).await {
        while let Ok(Some(ent)) = rd.next_entry().await {
            let name = ent.file_name().to_string_lossy().to_string();
            if !name.ends_with(".md") || name.eq_ignore_ascii_case("readme.md") {
                continue;
            }
            let slug = name.trim_end_matches(".md").to_string();
            let body = tokio::fs::read_to_string(ent.path()).await.unwrap_or_default();
            docs.push(json!({
                "slug": slug,
                "title": md_title(&body, &slug),
                "group": method_group(&slug),
                "size": body.len(),
            }));
        }
    }
    docs.sort_by_key(|d| {
        let slug = d["slug"].as_str().unwrap_or("");
        (method_order(slug), slug.to_string())
    });
    Json(json!({"ok": true, "count": docs.len(), "docs": docs}))
}

async fn get_method(State(st): State<Arc<AppState>>, AxPath(slug): AxPath<String>) -> Response {
    if !safe_slug(&slug) {
        return bad_request("bad slug");
    }
    let path = st.cfg.methods_dir.join(format!("{slug}.md"));
    match tokio::fs::read_to_string(&path).await {
        Ok(content) => Json(json!({
            "ok": true,
            "slug": slug,
            "title": md_title(&content, &slug),
            "group": method_group(&slug),
            "content": content,
        }))
        .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "method not found"}))).into_response(),
    }
}

// ---------------- 每日职测模拟卷 ----------------

async fn list_papers(State(st): State<Arc<AppState>>) -> Json<Value> {
    let mut items: Vec<Value> = Vec::new();
    if let Ok(mut rd) = tokio::fs::read_dir(&st.cfg.papers_dir).await {
        while let Ok(Some(ent)) = rd.next_entry().await {
            let name = ent.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().ends_with(".pdf") {
                continue;
            }
            let meta = ent.metadata().await.ok();
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let mtime = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            // 文件名形如 山东事业编职测模拟卷_2026-12-29.pdf，抽出日期
            let date = name
                .rsplit('_')
                .next()
                .map(|s| s.trim_end_matches(".pdf").to_string())
                .unwrap_or_default();
            items.push(json!({
                "name": name,
                "date": date,
                "size": size,
                "mtime": mtime,
                "url": format!("/api/papers/{}", urlencoding::encode(&name)),
            }));
        }
    }
    items.sort_by(|a, b| b["date"].as_str().unwrap_or("").cmp(a["date"].as_str().unwrap_or("")));
    Json(json!({"ok": true, "count": items.len(), "items": items}))
}

async fn get_paper(State(st): State<Arc<AppState>>, AxPath(name): AxPath<String>) -> Response {
    // 只允许纯文件名，杜绝目录穿越
    if name.contains('/') || name.contains('\\') || name.contains("..") || !name.to_lowercase().ends_with(".pdf") {
        return bad_request("bad name");
    }
    let path = st.cfg.papers_dir.join(&name);
    match tokio::fs::read(&path).await {
        Ok(bytes) => {
            let disp = format!("inline; filename*=UTF-8''{}", urlencoding::encode(&name));
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/pdf".to_string()),
                    (header::CONTENT_DISPOSITION, disp),
                    (header::CACHE_CONTROL, "public, max-age=600".to_string()),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "paper not found"}))).into_response(),
    }
}

// ---------------- AI 代理 ----------------

async fn ai_ask(State(st): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    ai::ask_stream(&st, body).await
}

async fn ai_ask_sync(State(st): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    ai::ask_sync(&st, body).await
}

async fn ai_generate(State(st): State<Arc<AppState>>, Json(body): Json<Value>) -> Response {
    ai::generate(&st, body).await
}

async fn ai_ping(State(st): State<Arc<AppState>>) -> Response {
    match ai::ping(&st).await {
        Ok(model) => Json(json!({"ok": true, "model": model})).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"ok": false, "error": e}))).into_response(),
    }
}

#[tokio::main]
async fn main() {
    let env_file = env_or("ENV_FILE", "/root/.hermes/.env");
    load_env_file(&env_file);

    let cfg = cfg();
    if cfg.ai_key.is_empty() {
        eprintln!("[warn] AI_API_KEY / OPENCODE_GO_API_KEY 为空，AI 功能会返回 502");
    }
    let bind = cfg.bind.clone();
    let state = Arc::new(AppState {
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(180))
            .build()
            .expect("reqwest client"),
        cfg: cfg.clone(),
    });

    let dist_index = cfg.dist_dir.join("index.html");
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/meta", get(get_meta))
        .route("/api/modules/{slug}", get(get_module))
        .route("/api/q/{slug}/{block}", get(get_block))
        .route("/api/news", get(get_news))
        .route("/api/methods", get(list_methods))
        .route("/api/methods/{slug}", get(get_method))
        .route("/api/papers", get(list_papers))
        .route("/api/papers/{name}", get(get_paper))
        .route("/api/ai/ask", post(ai_ask))
        .route("/api/ai/ask_sync", post(ai_ask_sync))
        .route("/api/ai/generate", post(ai_generate))
        .route("/api/ai/ping", get(ai_ping))
        .nest_service("/data", ServeDir::new(&cfg.data_dir))
        .nest_service("/images", ServeDir::new(&cfg.images_dir))
        .fallback_service(ServeDir::new(&cfg.dist_dir).fallback(ServeFile::new(dist_index)))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr: SocketAddr = bind.parse().unwrap_or_else(|_| "0.0.0.0:8096".parse().unwrap());
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind failed");
    println!(
        "[gongkao-server] listening on http://{addr} (data={}, dist={}, papers={}, ai={} / {})",
        cfg.data_dir.display(),
        cfg.dist_dir.display(),
        cfg.papers_dir.display(),
        cfg.ai_base,
        cfg.ai_model
    );
    axum::serve(listener, app).await.expect("server error");
}
