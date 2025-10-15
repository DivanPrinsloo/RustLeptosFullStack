#[cfg(feature = "ssr")]
pub mod connection;

pub mod modules;

#[cfg(feature = "ssr")]
pub use connection::{init_db_pool, test_db_connection, DbPool};

pub use modules::{StudentResponse, LecturerInfo};

#[cfg(feature = "ssr")]
pub use modules::{create_preset_student, authenticate_lecturer, get_lecturer_info};