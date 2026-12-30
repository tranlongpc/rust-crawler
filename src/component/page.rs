use gpui_kit::{Div, FontWeight, SharedString, div, prelude::*};

/// Khung chung của một trang: tiêu đề, nội dung gắn thêm bằng `.child(...)`.
pub fn page(title: impl Into<SharedString>) -> Div {
    div().flex().flex_col().gap_4().p_6().child(
        div()
            .text_xl()
            .font_weight(FontWeight::BOLD)
            .child(title.into()),
    )
}
