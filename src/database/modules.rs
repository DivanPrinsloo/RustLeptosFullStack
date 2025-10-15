// This file is intentionally empty to avoid compile-time table checking issues
// Database creation and migration happens automatically on login
// All authentication is handled directly in login_page.rs using runtime queries
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
use sqlx::SqlitePool;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudentResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LecturerInfo {
    pub id: i64,
    pub user_id: i64,
    pub first_name: String,
    pub surname: String,
    pub email: String,
    pub university_email: Option<String>,
    pub modules_teaching: i64,
}

// Simple function to insert a predetermined student (keep for compatibility)
#[cfg(feature = "ssr")]
pub async fn create_preset_student(pool: &SqlitePool) -> Result<StudentResponse, String> {
    // This now works with the old simple table for backward compatibility
    match sqlx::query("INSERT INTO student (name, surname) VALUES (?, ?)")
        .bind("Jane")
        .bind("Smith")
        .execute(pool)
        .await
    {
        Ok(_) => Ok(StudentResponse {
            success: true,
            message: "Student Jane Smith added successfully!".to_string(),
        }),
        Err(e) => Ok(StudentResponse {
            success: false,
            message: format!("Database error: {}", e),
        }),
    }
}

// Get lecturer information with module count
#[cfg(feature = "ssr")]
pub async fn get_lecturer_info(pool: &SqlitePool, user_id: i64) -> Result<Option<LecturerInfo>, String> {
    // Use runtime queries to avoid compile-time table checks
    let result = sqlx::query(
        "SELECT l.id, l.user_id, u.first_name, u.surname, u.email, l.university_email
         FROM lecturers l JOIN users u ON l.user_id = u.id WHERE l.user_id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await;

    match result {
        Ok(Some(row)) => {
            use sqlx::Row;
            Ok(Some(LecturerInfo {
                id: row.try_get("id").unwrap_or(0),
                user_id: row.try_get("user_id").unwrap_or(0),
                first_name: row.try_get("first_name").unwrap_or_default(),
                surname: row.try_get("surname").unwrap_or_default(),
                email: row.try_get("email").unwrap_or_default(),
                university_email: row.try_get("university_email").ok(),
                modules_teaching: 0, // Can be implemented later
            }))
        },
        Ok(None) => Ok(None),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

// Authenticate lecturer
#[cfg(feature = "ssr")]
pub async fn authenticate_lecturer(pool: &SqlitePool, email: &str, password: &str) -> Result<Option<LecturerInfo>, String> {
    // Use runtime queries to avoid compile-time table checks
    let result = sqlx::query(
        "SELECT id FROM users WHERE email = ? AND password_hash = ? AND user_type = 'lecturer' AND is_verified = TRUE"
    )
    .bind(email)
    .bind(password)
    .fetch_optional(pool)
    .await;

    match result {
        Ok(Some(row)) => {
            use sqlx::Row;
            let user_id: i64 = row.try_get("id").unwrap_or(0);
            get_lecturer_info(pool, user_id).await
        },
        Ok(None) => Ok(None),
        Err(e) => Err(format!("Authentication error: {}", e)),
    }
}
