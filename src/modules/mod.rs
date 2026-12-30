//! Tính năng: mỗi tính năng một thư mục con (`users/`, `crawl/`...), chứa logic nghiệp vụ
//! và service riêng của nó. Service dùng chung đặt ở `xcore::services`.
//!
//! Không render UI. `templates/views` gọi vào đây; đây gọi `xcore`, không phụ thuộc `configs`.

pub mod users;
