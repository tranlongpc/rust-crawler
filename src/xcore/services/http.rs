use crate::xcore::Result;
use std::time::Duration;
use ureq::{Agent, ResponseExt};
use url::Url;

pub struct Response {
    /// URL cuối sau redirect, dùng làm gốc để nối link tương đối.
    pub url: Url,
    pub status: u16,
    /// `None` nếu không phải HTML (ảnh, PDF...): không tải body.
    pub html: Option<String>,
}

/// Tạo một lần cho mỗi job để dùng lại kết nối.
pub fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        // 404, 500 vẫn là kết quả cần lưu, không phải lỗi.
        .http_status_as_error(false)
        .user_agent(concat!("crawler/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent()
}

/// Body tối đa 10 MB (mặc định của ureq), quá thì trả lỗi.
pub fn fetch(agent: &Agent, url: &Url) -> Result<Response> {
    let mut res = agent.get(url.as_str()).call()?;
    let final_url = Url::parse(&res.get_uri().to_string())?;
    let is_html = res
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            let value = value.to_ascii_lowercase();
            value.starts_with("text/html") || value.starts_with("application/xhtml+xml")
        });
    let html = if is_html {
        Some(res.body_mut().read_to_string()?)
    } else {
        None
    };
    Ok(Response {
        url: final_url,
        status: res.status().as_u16(),
        html,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    /// Server HTTP một lần: trả từng response theo thứ tự cho từng kết nối.
    fn serve(responses: Vec<String>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            for (stream, res) in listener.incoming().zip(responses) {
                let mut stream = stream.unwrap();
                let mut buf = [0; 4096];
                let _ = stream.read(&mut buf);
                stream.write_all(res.as_bytes()).unwrap();
            }
        });
        addr
    }

    fn response(status: &str, content_type: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    #[test]
    fn fetch_html_404_binary_and_redirect() {
        let addr = serve(vec![
            response("200 OK", "text/html; charset=utf-8", "<title>Hi</title>"),
            response("404 Not Found", "text/html", "missing"),
            response("200 OK", "image/png", "PNG"),
            "HTTP/1.1 301 Moved Permanently\r\nLocation: /new\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
            response("200 OK", "text/html", "moved"),
        ]);
        let agent = agent();
        let url = |path: &str| Url::parse(&format!("{addr}{path}")).unwrap();

        let res = fetch(&agent, &url("/a")).unwrap();
        assert_eq!(res.status, 200);
        assert_eq!(res.url, url("/a"));
        assert_eq!(res.html.as_deref(), Some("<title>Hi</title>"));

        let res = fetch(&agent, &url("/missing")).unwrap();
        assert_eq!(res.status, 404);

        let res = fetch(&agent, &url("/logo.png")).unwrap();
        assert_eq!(res.html, None);

        // Theo redirect, `url` là địa chỉ mới.
        let res = fetch(&agent, &url("/old")).unwrap();
        assert_eq!(res.url, url("/new"));
        assert_eq!(res.html.as_deref(), Some("moved"));
    }

    /// Cần mạng: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn fetch_real_https() {
        let res = fetch(&agent(), &Url::parse("https://example.com/").unwrap()).unwrap();
        assert_eq!(res.status, 200);
        assert!(res.html.unwrap().contains("Example Domain"));
    }
}
