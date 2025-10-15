#[cfg(feature = "ssr")]
use sqlx::SqlitePool;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub user_type: Option<String>,
    pub user_id: Option<i64>,
    pub first_name: Option<String>,
    pub surname: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: i64,
    pub user_type: String,
    pub first_name: String,
    pub surname: String,
    pub email: String,
    pub is_verified: bool,
}

// Authenticate user with email and password
#[cfg(feature = "ssr")]
pub async fn authenticate_user(pool: &SqlitePool, email: &str, password: &str) -> Result<LoginResponse, String> {
    // Simple password check (in production, use proper hashing)
    match sqlx::query_as!(
        UserInfo,
        "SELECT id, user_type, first_name, surname, email, is_verified FROM users WHERE email = ? AND password_hash = ?",
        email,
        password
    )
    .fetch_optional(pool)
    .await
    {
        Ok(Some(user)) => {
            if !user.is_verified {
                return Ok(LoginResponse {
                    success: false,
                    message: "Account not verified. Please check your email.".to_string(),
                    user_type: None,
                    user_id: None,
                    first_name: None,
                    surname: None,
                });
            }

            Ok(LoginResponse {
                success: true,
                message: format!("Welcome, {} {}!", user.first_name, user.surname),
                user_type: Some(user.user_type),
                user_id: Some(user.id),
                first_name: Some(user.first_name),
                surname: Some(user.surname),
            })
        },
        Ok(None) => Ok(LoginResponse {
            success: false,
            message: "Invalid email or password".to_string(),
            user_type: None,
            user_id: None,
            first_name: None,
            surname: None,
        }),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

// Get student details by user_id
#[cfg(feature = "ssr")]
pub async fn get_student_details(pool: &SqlitePool, user_id: i64) -> Result<Option<(String, String)>, String> {
    match sqlx::query_as::<_, (String, String)>(
        "SELECT student_number, student_email FROM students WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}

// Get lecturer details by user_id
#[cfg(feature = "ssr")]
pub async fn get_lecturer_details(pool: &SqlitePool, user_id: i64) -> Result<Option<(String, bool)>, String> {
    match sqlx::query_as::<_, (String, bool)>(
        "SELECT university_email, first_line_comp_complete FROM lecturers WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    {
        Ok(result) => Ok(result),
        Err(e) => Err(format!("Database error: {}", e)),
    }
}
