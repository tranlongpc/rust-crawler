//! Service dùng chung cho mọi tính năng trong `modules`: `http` tải trang, `html` lấy title và link.
//! Hàm chạy đồng bộ, gọi trong `cx.background_spawn` để không chặn UI.
// Bỏ dòng dưới khi có tính năng gọi vào (bước 4).
#![allow(dead_code)]

pub mod html;
pub mod http;
