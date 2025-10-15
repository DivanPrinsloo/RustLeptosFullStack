use leptos::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
use sqlx::{FromRow, Row};
#[cfg(feature = "ssr")]
use crate::database::init_db_pool;
use leptos::server_fn::ServerFnError;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub user_type: Option<String>,
    pub full_name: Option<String>,
}

#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerModule {
    pub module_code: String,
    pub module_title: Option<String>,
    pub next_session_date: Option<String>,
    pub building_name: Option<String>,
    pub room_number: Option<String>,
    pub credits: Option<i32>, 
}


#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LecturerSession {
    pub id: Option<i64>,
    pub module_code: Option<String>,     
    pub module_title: Option<String>,
    pub session_name: Option<String>,
    pub session_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub building_name: Option<String>,
    pub room_number: Option<String>,
}

#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDetails {
    pub module_code: String,
    pub module_title: Option<String>,
    pub next_session_date: Option<String>,
    pub building_name: Option<String>,
    pub room_number: Option<String>,
    pub credits: Option<i32>, 
}


#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StudentInfo {
    pub student_id: i64,
    pub student_number: String,
    pub student_email: String,
    pub first_name: String,
    pub surname: String,
}

// ========================
// Student Lookup (Email + Student Number)
// ========================
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentRecord {
    pub id: i64,
    pub user_id: i64,
    pub student_number: String,
    pub student_email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentResponse {
    pub success: bool,
    pub message: String,
    pub student_email: Option<String>,
    pub student_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleAttendanceStats {
    pub module_code: String,
    pub attended: i64,
    pub total: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAttendanceSummary {
    pub attended: i64,
    pub total: i64,
    pub missed: i64,
    pub streak: i64,
    pub percentage: f64,
}

#[server(GetModuleAttendanceStats, "/api")]
pub async fn get_module_attendance_stats(module_code: String) -> Result<ModuleAttendanceStats, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = crate::database::init_db_pool().await.map_err(ServerFnError::new)?;

        let row = sqlx::query(
            r#"
            SELECT
                COUNT(CASE WHEN ar.attendance_status = 'present' THEN 1 END) AS attended,
                COUNT(*) AS total
            FROM attendance_records ar
            JOIN session_instances si ON ar.session_instance_id = si.id
            JOIN sessions s ON si.session_id = s.id
            JOIN modules m ON s.module_id = m.id
            WHERE m.module_code = ?
            "#
        )
        .bind(&module_code)
        .fetch_one(&pool)
        .await
        .map_err(ServerFnError::new)?;

        let attended: i64 = row.try_get("attended").unwrap_or(0);
        let total: i64 = row.try_get("total").unwrap_or(0);

        let percentage = if total > 0 {
            (attended as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        Ok(ModuleAttendanceStats {
            module_code,
            attended,
            total,
            percentage,
        })
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(ModuleAttendanceStats {
            module_code,
            attended: 0,
            total: 0,
            percentage: 0.0,
        })
    }
}

#[server(GetStudentByNumber, "/api")]
pub async fn get_student_by_number(student_number: String, student_email: String) -> Result<StudentResponse, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = crate::database::init_db_pool().await.map_err(ServerFnError::new)?;

        leptos::logging::log!("🔍 Checking student with email={} and number={}", student_email, student_number);

        // Match student by both email and student_number
        let student = sqlx::query_as::<_, StudentRecord>(
            r#"
            SELECT id, user_id, student_number, student_email
            FROM students
            WHERE student_number = ? AND student_email = ?
            "#
        )
        .bind(&student_number)
        .bind(&student_email)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

        match student {
            Some(s) => {
                leptos::logging::log!("✅ Student found: {}", s.student_email);
                Ok(StudentResponse {
                    success: true,
                    message: format!("Welcome, {}!", s.student_email),
                    student_email: Some(s.student_email),
                    student_number: Some(s.student_number),
                })
            }
            None => {
                leptos::logging::log!("❌ No student found for number={} and email={}", student_number, student_email);
                Ok(StudentResponse {
                    success: false,
                    message: "Invalid student credentials.".to_string(),
                    student_email: None,
                    student_number: None,
                })
            }
        }
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(StudentResponse {
            success: false,
            message: "SSR not enabled".to_string(),
            student_email: None,
            student_number: None,
        })
    }
}

#[server(CheckStudentLogin, "/api")]
pub async fn check_student_login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = init_db_pool().await.map_err(ServerFnError::new)?;

        leptos::logging::log!("🔍 Attempting login for {}", email);

        let result = sqlx::query(
            r#"
            SELECT user_type, is_verified, first_name, surname, password_hash
            FROM users 
            WHERE email = ? AND user_type = 'student'
            "#
        )
        .bind(&email)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

        match result {
            Some(row) => {
                let stored_hash: String = row.try_get("password_hash").unwrap_or_default();

                // For now compare plaintext (replace with bcrypt::verify later)
                let valid = stored_hash == password;

                if !valid {
                    leptos::logging::log!("❌ Invalid password for {}", email);
                    return Ok(LoginResponse {
                        success: false,
                        message: "Invalid student credentials".to_string(),
                        user_type: None,
                        full_name: None,
                    });
                }

                let user_type: String = row.try_get("user_type").unwrap_or_default();
                let is_verified: bool = row.try_get("is_verified").unwrap_or(false);
                let first_name: String = row.try_get("first_name").unwrap_or_default();
                let surname: String = row.try_get("surname").unwrap_or_default();
                let full_name = format!("{} {}", first_name, surname);

                if is_verified {
                    Ok(LoginResponse {
                        success: true,
                        message: format!("Welcome, {}!", full_name),
                        user_type: Some(user_type),
                        full_name: Some(full_name),
                    })
                } else {
                    Ok(LoginResponse {
                        success: false,
                        message: "Account not verified".to_string(),
                        user_type: None,
                        full_name: None,
                    })
                }
            }
            None => Ok(LoginResponse {
                success: false,
                message: "Student not found".to_string(),
                user_type: None,
                full_name: None,
            }),
        }
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(LoginResponse {
            success: false,
            message: "SSR not enabled — running in CSR mode".to_string(),
            user_type: Some("student".to_string()),
            full_name: None,
        })
    }
}

#[server(UpdateStudentPassword, "/api")]
pub async fn update_student_password(email: String, new_password: String) -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = init_db_pool().await.map_err(ServerFnError::new)?;

        // Verify user exists
        let user = sqlx::query("SELECT id FROM users WHERE email = ? AND user_type = 'student'")
            .bind(&email)
            .fetch_optional(&pool)
            .await
            .map_err(ServerFnError::new)?;

        if user.is_none() {
            leptos::logging::log!("⚠️ No student found for {}", email);
            return Err(ServerFnError::new("Student not found"));
        }

        leptos::logging::log!("🔄 Updating password for {}", email);

        // Update password_hash directly
        sqlx::query("UPDATE users SET password_hash = ? WHERE email = ? AND user_type = 'student'")
            .bind(&new_password)
            .bind(&email)
            .execute(&pool)
            .await
            .map_err(ServerFnError::new)?;

        leptos::logging::log!("✅ Password updated for {}", email);
        Ok(true)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(false)
    }
}

#[server(UpdateLecturerPassword, "/api")]
pub async fn update_lecturer_password(email: String, new_password: String) -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = init_db_pool().await.map_err(ServerFnError::new)?;

        // Verify user exists
        let user = sqlx::query("SELECT id FROM users WHERE email = ? AND user_type = 'lecturer'")
            .bind(&email)
            .fetch_optional(&pool)
            .await
            .map_err(ServerFnError::new)?;

        if user.is_none() {
            leptos::logging::log!("⚠️ No lecturer found for {}", email);
            return Err(ServerFnError::new("Lecturer not found"));
        }

        leptos::logging::log!("🔄 Updating lecturer password for {}", email);

        // Update password_hash directly
        sqlx::query("UPDATE users SET password_hash = ? WHERE email = ? AND user_type = 'lecturer'")
            .bind(&new_password)
            .bind(&email)
            .execute(&pool)
            .await
            .map_err(ServerFnError::new)?;

        leptos::logging::log!("✅ Lecturer password updated for {}", email);
        Ok(true)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(false)
    }
}


#[server(GetModuleByCode, "/api")]
pub async fn get_module_by_code(code: String) -> Result<ModuleDetails, ServerFnError> {
    let pool = init_db_pool().await.map_err(ServerFnError::new)?;
    let module = sqlx::query_as::<_, ModuleDetails>(
        r#"
        SELECT 
            m.module_code,
            m.module_title,
            s.session_date AS next_session_date,
            c.building_name,
            c.room_number,
            m.credits -- ✅ Include credits
        FROM modules m
        LEFT JOIN sessions s ON m.id = s.module_id
        LEFT JOIN classrooms c ON s.classroom_id = c.id
        WHERE m.module_code = ?
        LIMIT 1
        "#
    )
    .bind(code)
    .fetch_one(&pool)
    .await
    .map_err(ServerFnError::new)?;

    Ok(module)
}


#[server(RegisterStudent, "/api")]
pub async fn register_student(
    name: String,
    surname: String,
    email: String,
    password: String,
) -> Result<String, ServerFnError> {
    use bcrypt::{hash, DEFAULT_COST};
    use sqlx::Row;
    use rand::{Rng, SeedableRng};
    use rand::rngs::StdRng;

    // ✅ Connect to DB
    let pool = crate::database::init_db_pool()
        .await
        .map_err(ServerFnError::new)?;

    leptos::logging::log!("🧩 Attempting to register student: {}", email);

    // ✅ Check if user already exists
    let existing = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(&email)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

    if existing.is_some() {
        return Err(ServerFnError::new("Email already registered."));
    }

    // ✅ Hash password
    let hashed = hash(&password, DEFAULT_COST)
        .map_err(|e| ServerFnError::new(format!("Password hash failed: {}", e)))?;

    // ✅ Insert into users
    sqlx::query(
        r#"
        INSERT INTO users (user_type, first_name, surname, email, password_hash, is_verified)
        VALUES ('student', ?, ?, ?, ?, TRUE)
        "#,
    )
    .bind(&name)
    .bind(&surname)
    .bind(&email)
    .bind(&hashed)
    .execute(&pool)
    .await
    .map_err(ServerFnError::new)?;

    // ✅ Get new user ID
    let user_id: i64 = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(&email)
        .fetch_one(&pool)
        .await
        .map_err(ServerFnError::new)?
        .try_get("id")
        .unwrap_or_default();

    // ✅ Generate random student number
    let mut rng = StdRng::from_entropy();
    let random_num: u32 = rng.gen_range(100_000..999_999);
    let student_number = format!("STU{}", random_num);

    // ✅ Insert into students
    sqlx::query(
        r#"
        INSERT INTO students (user_id, student_number, student_email)
        VALUES (?, ?, ?)
        "#
    )
    .bind(user_id)
    .bind(&student_number)
    .bind(&email)
    .execute(&pool)
    .await
    .map_err(ServerFnError::new)?;

    leptos::logging::log!(
        "✅ Student successfully registered: {} ({} / {})",
        email,
        student_number,
        user_id
    );

    Ok(format!(
        "Student account created successfully for {} {} (Student Number: {})",
        name, surname, student_number
    ))
}




#[server(UpdateModuleDetails, "/api")]
pub async fn update_module_details(
    module_code: String,
    title: String,
    schedule: String,
    building: String,
    room: String,
    credits: i32, // ✅ New parameter
) -> Result<(), ServerFnError> {
    let pool = init_db_pool().await.map_err(ServerFnError::new)?;

    // ✅ Update module title, description (as schedule), and credits
    sqlx::query(
        r#"
        UPDATE modules
        SET module_title = ?, description = ?, credits = ?
        WHERE module_code = ?
        "#
    )
    .bind(&title)
    .bind(&schedule)
    .bind(&credits)
    .bind(&module_code)
    .execute(&pool)
    .await
    .map_err(ServerFnError::new)?;

    // ✅ Update classroom info
    sqlx::query(
        r#"
        UPDATE classrooms
        SET building_name = ?, room_number = ?
        WHERE module_id = (SELECT id FROM modules WHERE module_code = ?)
        "#
    )
    .bind(&building)
    .bind(&room)
    .bind(&module_code)
    .execute(&pool)
    .await
    .map_err(ServerFnError::new)?;

    Ok(())
}


#[server(GetStudentsByModule, "/api")]
pub async fn get_students_by_module(module_code: String) -> Result<Vec<StudentInfo>, ServerFnError> {
    let pool = crate::database::init_db_pool().await.map_err(ServerFnError::new)?;

    // 🧠 Debug start
    leptos::logging::log!("📚 Fetching students for module: {}", module_code);

    let students = sqlx::query_as!(
        StudentInfo,
        r#"
        SELECT 
            s.id AS student_id,
            s.student_number,
            COALESCE(s.student_email, '') AS student_email,
            COALESCE(u.first_name, '') AS first_name,
            COALESCE(u.surname, '') AS surname
        FROM module_enrollments me
        JOIN students s ON me.student_id = s.id
        JOIN users u ON s.user_id = u.id
        JOIN modules m ON me.module_id = m.id
        WHERE m.module_code = ?
        ORDER BY u.surname, u.first_name
        "#,
        module_code
    )
    .fetch_all(&pool)
    .await
    .map_err(ServerFnError::new)?;

    // ✅ Debug after fetch
    leptos::logging::log!("✅ Found {} students", students.len());

    Ok(students)
}




#[server(GetSessionsByLecturer, "/api")]
pub async fn get_sessions_by_lecturer(lecturer_name: String) -> Result<Vec<LecturerSession>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let pool = init_db_pool().await.map_err(ServerFnError::new)?;

        let rows = sqlx::query_as::<_, LecturerSession>(
            r#"
            SELECT 
                s.id,
                m.module_code,
                m.module_title,
                s.session_name,
                s.session_date,
                s.start_time,
                s.end_time,
                c.building_name,
                c.room_number
            FROM sessions s
            JOIN modules m ON s.module_id = m.id
            JOIN classrooms c ON s.classroom_id = c.id
            JOIN users u ON s.lecturer_id = u.id
            WHERE u.first_name || ' ' || u.surname = ?
            ORDER BY s.session_date ASC, s.start_time ASC
            "#
        )
        .bind(lecturer_name)
        .fetch_all(&pool)
        .await
        .map_err(ServerFnError::new)?;

        Ok(rows)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(vec![])
    }
}




#[server(CheckUserExists, "/api")]
pub async fn check_user_exists(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use bcrypt::verify;
    use sqlx::Row;

    let pool = init_db_pool().await.map_err(ServerFnError::new)?;

    // ✅ Fetch user by email (don’t filter by password yet)
    let result = sqlx::query(
        "SELECT user_type, is_verified, first_name, surname, password_hash
         FROM users
         WHERE email = ?"
    )
    .bind(&email)
    .fetch_optional(&pool)
    .await
    .map_err(ServerFnError::new)?;

    match result {
        Some(row) => {
            let stored_hash: String = row.try_get("password_hash").unwrap_or_default();

            // ✅ Try bcrypt verification first
            let bcrypt_match = verify(&password, &stored_hash).unwrap_or(false);

            // ✅ Fallback: If not bcrypt, check plaintext equality
            let plaintext_match = stored_hash == password;

            if !(bcrypt_match || plaintext_match) {
                leptos::logging::log!("❌ Password mismatch for user: {}", email);
                return Ok(LoginResponse {
                    success: false,
                    message: "Invalid credentials".to_string(),
                    user_type: None,
                    full_name: None,
                });
            }

            let user_type: String = row.try_get("user_type").unwrap_or_default();
            let is_verified: bool = row.try_get("is_verified").unwrap_or(false);
            let first_name: String = row.try_get("first_name").unwrap_or_default();
            let surname: String = row.try_get("surname").unwrap_or_default();
            let full_name = format!("{} {}", first_name, surname);

            if is_verified {
                Ok(LoginResponse {
                    success: true,
                    message: format!("Welcome, {}!", full_name),
                    user_type: Some(user_type),
                    full_name: Some(full_name),
                })
            } else {
                Ok(LoginResponse {
                    success: false,
                    message: "Account not verified".to_string(),
                    user_type: None,
                    full_name: None,
                })
            }
        }

        None => {
            leptos::logging::log!("❌ No user found for {}", email);
            Ok(LoginResponse {
                success: false,
                message: "User not found".to_string(),
                user_type: None,
                full_name: None,
            })
        }
    }
}


// Login user for SQLite
#[server(Login, "/api")]
pub async fn login_user(
    email: String,
    password: String,
    remember: bool,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let pool = init_db_pool().await
            .map_err(ServerFnError::new)?;

        // Query user by email
        let user_row = sqlx::query(
            "SELECT id, first_name, surname, password_hash, user_type FROM users WHERE email = ?"
        )
        .bind(&email)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

        let user_row = match user_row {
            Some(row) => row,
            None => return Err(ServerFnError::new("Invalid credentials")),
        };

        let password_hash: String = user_row.try_get("password_hash").unwrap_or_default();
        let valid = password == password_hash; // Replace with bcrypt if you use it

        if !valid {
            return Err(ServerFnError::new("Invalid credentials"));
        }

        let user_id: i64 = user_row.try_get("id").unwrap_or_default();
        let user_type: String = user_row.try_get("user_type").unwrap_or_default();

        // Get role-specific id (example for lecturer/student tables)
        let _role_specific_id: Option<i64> = match user_type.as_str() {
            "student" => {
                let result = sqlx::query(
                    "SELECT id FROM Student WHERE user_id = ?"
                )
                .bind(user_id)
                .fetch_optional(&pool)
                .await
                .map_err(ServerFnError::new)?;
                result.and_then(|row| row.try_get("id").ok())
            }
            "lecturer" => {
                let result = sqlx::query(
                    "SELECT id FROM Lecturer WHERE user_id = ?"
                )
                .bind(user_id)
                .fetch_optional(&pool)
                .await
                .map_err(ServerFnError::new)?;
                result.and_then(|row| row.try_get("id").ok())
            }
            _ => None,
        };

        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        Ok(())
    }
}

#[server(GetLecturerName, "/api")]
pub async fn get_lecturer_name(user_id: i64) -> Result<String, ServerFnError> {
    use sqlx::Row;
    let pool = init_db_pool().await.map_err(ServerFnError::new)?;

    let result = sqlx::query("SELECT first_name, surname FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

    if let Some(row) = result {
        let full_name = format!(
            "Dr {} {}",
            row.try_get::<String, _>("first_name").unwrap_or_default(),
            row.try_get::<String, _>("surname").unwrap_or_default()
        );
        Ok(full_name)
    } else {
        Err(ServerFnError::new("User not found"))
    }
}

#[server(RegisterLecturer, "/api")]
pub async fn register_lecturer(
    name: String,
    surname: String,
    email: String,
    password: String,
) -> Result<String, ServerFnError> {
    use bcrypt::{hash, DEFAULT_COST};
    use sqlx::Row;

    let pool = crate::database::init_db_pool()
        .await
        .map_err(ServerFnError::new)?;

    // Check if lecturer exists
    let existing = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(&email)
        .fetch_optional(&pool)
        .await
        .map_err(ServerFnError::new)?;

    if existing.is_some() {
        return Err(ServerFnError::new("Email already registered."));
    }

    // Hash password
    let hashed = hash(&password, DEFAULT_COST)
        .map_err(|e| ServerFnError::new(format!("Password hash failed: {}", e)))?;

    // Create user
    sqlx::query(
        "INSERT INTO users (user_type, first_name, surname, email, password_hash, is_verified)
         VALUES ('lecturer', ?, ?, ?, ?, TRUE)"
    )
    .bind(&name)
    .bind(&surname)
    .bind(&email)
    .bind(&hashed)
    .execute(&pool)
    .await
    .map_err(ServerFnError::new)?;

    // Get user_id
    let user_id: i64 = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(&email)
        .fetch_one(&pool)
        .await
        .map_err(ServerFnError::new)?
        .try_get("id")
        .unwrap_or_default();

    // Create lecturer entry
    sqlx::query("INSERT INTO lecturers (user_id, university_email) VALUES (?, ?)")
        .bind(user_id)
        .bind(&email)
        .execute(&pool)
        .await
        .map_err(ServerFnError::new)?;

    // ✅ Auto-populate default modules for this lecturer
    let default_modules = vec![
        ("CSL101", "Introduction to Programming"),
        ("CSL102", "Data Structures"),
        ("CSL103", "Algorithms and Logic"),
    ];

    for (code, title) in &default_modules {
        sqlx::query("INSERT INTO modules (lecturer_id, module_code, module_title, credits)
                     VALUES (?, ?, ?, 120)")
            .bind(user_id)
            .bind(code)
            .bind(title)
            .execute(&pool)
            .await
            .map_err(ServerFnError::new)?;
    }

    // ✅ Auto-create classrooms and sessions
    let modules = sqlx::query("SELECT id, module_code FROM modules WHERE lecturer_id = ?")
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(ServerFnError::new)?;

    for module in modules {
        let module_id: i64 = module.try_get("id")?;
        let module_code: String = module.try_get("module_code")?;

        // Create a classroom for each module
        sqlx::query("INSERT INTO classrooms (module_id, building_name, room_number, latitude, longitude)
                     VALUES (?, ?, ?, -26.2041, 28.0473)")
            .bind(module_id)
            .bind("Innovation Building")
            .bind(format!("Room {}", &module_code))
            .execute(&pool)
            .await
            .map_err(ServerFnError::new)?;

        // Create one upcoming session per module
        sqlx::query(
            "INSERT INTO sessions (module_id, classroom_id, lecturer_id, session_name, session_date, start_time, end_time, max_attendees, is_recurring)
             VALUES (?, (SELECT id FROM classrooms WHERE module_id = ? LIMIT 1), ?, ?, DATE('now', '+7 days'), '09:00:00', '10:30:00', 30, FALSE)"
        )
        .bind(module_id)
        .bind(module_id)
        .bind(user_id)
        .bind(format!("{} Lecture 1", &module_code))
        .execute(&pool)
        .await
        .map_err(ServerFnError::new)?;
    }

    Ok(format!(
        "Lecturer {} {} registered successfully with default modules and sessions.",
        name, surname
    ))
}


#[server(GetModulesByLecturer, "/api")]
pub async fn get_modules_by_lecturer(lecturer_name: String) -> Result<Vec<LecturerModule>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = crate::database::init_db_pool().await.map_err(ServerFnError::new)?;

        let modules = sqlx::query_as::<_, LecturerModule>(
            r#"
            SELECT 
                m.module_code,
                m.module_title,
                MIN(s.session_date) AS next_session_date,
                c.building_name,
                c.room_number,
                m.credits
            FROM modules m
            LEFT JOIN sessions s ON s.module_id = m.id
            LEFT JOIN classrooms c ON s.classroom_id = c.id
            JOIN users u ON u.id = m.lecturer_id
            WHERE u.first_name || ' ' || u.surname = ?
            GROUP BY m.module_code, m.module_title, c.building_name, c.room_number, m.credits
            ORDER BY m.module_code
            "#
        )

        .bind(lecturer_name)
        .fetch_all(&pool)
        .await
        .map_err(ServerFnError::new)?;

        Ok(modules)
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(vec![])
    }
}

#[server(GetSessionById, "/api")]
pub async fn get_session_by_id(session_id: String) -> Result<LecturerSession, ServerFnError> {
    use crate::database::init_db_pool;
    let pool = init_db_pool().await.map_err(ServerFnError::new)?;

    leptos::logging::log!("🧩 Fetching session by ID: {}", session_id);

    let session = sqlx::query_as::<_, LecturerSession>(
        r#"
        SELECT 
            s.id,
            m.module_code,               -- ✅ Added
            m.module_title,
            s.session_name,
            s.session_date,
            s.start_time,
            s.end_time,
            c.building_name,
            c.room_number
        FROM sessions s
        JOIN classrooms c ON s.classroom_id = c.id
        JOIN modules m ON s.module_id = m.id
        WHERE s.id = ?
        "#
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .map_err(ServerFnError::new)?;

    leptos::logging::log!(
        "✅ Session fetched: {:?} ({:?})",
        session.module_code,
        session.module_title
    );

    Ok(session)
}

#[server(GetStudentAttendanceSummary, "/api")]
pub async fn get_student_attendance_summary(
    student_number: String,
    module_code: String,
) -> Result<StudentAttendanceSummary, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use sqlx::Row;
        let pool = crate::database::init_db_pool().await.map_err(ServerFnError::new)?;

        // Get basic stats
        let row = sqlx::query(
            r#"
            SELECT
                COUNT(*) AS total,
                SUM(CASE WHEN ar.attendance_status = 'present' THEN 1 ELSE 0 END) AS attended,
                SUM(CASE WHEN ar.attendance_status = 'absent' THEN 1 ELSE 0 END) AS missed
            FROM attendance_records ar
            JOIN students s ON ar.student_id = s.id
            JOIN session_instances si ON ar.session_instance_id = si.id
            JOIN sessions ss ON si.session_id = ss.id
            JOIN modules m ON ss.module_id = m.id
            WHERE s.student_number = ? AND m.module_code = ?
            "#
        )
        .bind(&student_number)
        .bind(&module_code)
        .fetch_one(&pool)
        .await
        .map_err(ServerFnError::new)?;

        let attended: i64 = row.try_get("attended").unwrap_or(0);
        let missed: i64 = row.try_get("missed").unwrap_or(0);
        let total: i64 = row.try_get("total").unwrap_or(0);
        let percentage = if total > 0 {
            (attended as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        // Calculate streak (consecutive “present”)
        let streak_row = sqlx::query(
            r#"
            SELECT attendance_status
            FROM attendance_records ar
            JOIN students s ON ar.student_id = s.id
            JOIN session_instances si ON ar.session_instance_id = si.id
            JOIN sessions ss ON si.session_id = ss.id
            JOIN modules m ON ss.module_id = m.id
            WHERE s.student_number = ? AND m.module_code = ?
            ORDER BY ar.marked_at DESC
            "#
        )
        .bind(&student_number)
        .bind(&module_code)
        .fetch_all(&pool)
        .await
        .map_err(ServerFnError::new)?;

        let mut streak = 0;
        for r in streak_row {
            let status: String = r.try_get("attendance_status").unwrap_or_default();
            if status == "present" {
                streak += 1;
            } else {
                break;
            }
        }

        Ok(StudentAttendanceSummary {
            attended,
            missed,
            total,
            streak,
            percentage,
        })
    }

    #[cfg(not(feature = "ssr"))]
    {
        Ok(StudentAttendanceSummary {
            attended: 0,
            missed: 0,
            total: 0,
            streak: 0,
            percentage: 0.0,
        })
    }
}