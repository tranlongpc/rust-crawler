use scraper::{Html, Selector};
use std::collections::HashSet;
use url::Url;

pub struct Parsed {
    pub title: Option<String>,
    /// Link http(s) tuyệt đối, bỏ `#fragment`, không trùng, giữ thứ tự xuất hiện.
    pub links: Vec<Url>,
}

/// `base`: URL của trang (sau redirect), để nối link tương đối.
pub fn parse(base: &Url, html: &str) -> Parsed {
    let doc = Html::parse_document(html);
    let title = doc
        .select(&selector("title"))
        .next()
        .map(|el| {
            el.text()
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|title| !title.is_empty());
    // `<base href>` đổi gốc của link tương đối.
    let base = doc
        .select(&selector("base[href]"))
        .next()
        .and_then(|el| base.join(el.attr("href")?.trim()).ok())
        .unwrap_or_else(|| base.clone());
    let mut seen = HashSet::new();
    let links = doc
        .select(&selector("a[href]"))
        .filter_map(|el| base.join(el.attr("href")?.trim()).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .map(|mut url| {
            url.set_fragment(None);
            url
        })
        .filter(|url| seen.insert(url.clone()))
        .collect();
    Parsed { title, links }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("selector cố định phải hợp lệ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_and_links() {
        let base = Url::parse("https://example.com/blog/post").unwrap();
        let html = r##"
            <html><head><title>
                Xin   chào
            </title></head><body>
                <a href="/about">a</a>
                <a href="next">b</a>
                <a href=" https://other.com/x#top ">c</a>
                <a href="https://other.com/x">trùng sau khi bỏ fragment</a>
                <a href="#section">cùng trang</a>
                <a href="mailto:a@b.c">mail</a>
                <a href="javascript:void(0)">js</a>
                <a>không href</a>
            </body></html>"##;
        let parsed = parse(&base, html);
        assert_eq!(parsed.title.as_deref(), Some("Xin chào"));
        let links: Vec<_> = parsed.links.iter().map(Url::as_str).collect();
        assert_eq!(
            links,
            [
                "https://example.com/about",
                "https://example.com/blog/next",
                "https://other.com/x",
                "https://example.com/blog/post",
            ]
        );
    }

    #[test]
    fn base_href_and_no_title() {
        let base = Url::parse("https://example.com/a/b").unwrap();
        let parsed = parse(
            &base,
            r#"<base href="https://cdn.example.com/root/"><a href="page">x</a>"#,
        );
        assert_eq!(parsed.title, None);
        assert_eq!(
            parsed.links[0].as_str(),
            "https://cdn.example.com/root/page"
        );
    }
}
