use gpui_kit::{Svg, prelude::*, svg};

/// Logo app (`assets/logo.svg`), một màu. Người gọi đặt kích thước và `text_color`.
pub fn logo() -> Svg {
    svg()
        .data(include_bytes!("../../../assets/logo.svg"))
        .flex_none()
}
