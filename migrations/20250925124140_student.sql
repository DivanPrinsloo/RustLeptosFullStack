-- Attendify Database Schema
-- Based on the provided database diagrams

-- ==============================================
-- USERS TABLE (Central authentication table)
-- ==============================================
CREATE TABLE users (
    id INTEGER PRIMARY KEY ,
    user_type TEXT NOT NULL CHECK (user_type IN ('student', 'lecturer')),
    first_name TEXT NOT NULL,
    surname TEXT NOT NULL,
    email TEXT UNIQUE,
    password_hash TEXT NOT NULL,
    is_verified BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    last_login TIMESTAMP
);

-- ==============================================
-- VERIFICATION CODES TABLE
-- ==============================================
CREATE TABLE verification_codes (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER NOT NULL,
    code TEXT NOT NULL,
    code_type TEXT CHECK (code_type IN ('email_verification', 'password_reset')) NOT NULL,
    expires_at TIMESTAMP NOT NULL,
    used_at TIMESTAMP,
    attempts INTEGER DEFAULT 0,
    max_attempts INTEGER DEFAULT 3,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- ==============================================
-- DEVICE TOKENS TABLE
-- ==============================================
CREATE TABLE device_tokens (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER NOT NULL,
    token_hash TEXT NOT NULL,
    expires_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- ==============================================
-- NOTIFICATIONS TABLE
-- ==============================================
CREATE TABLE notifications (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER NOT NULL,
    notification_type TEXT CHECK (notification_type IN ('qr_generated', 'absence_submitted', 'report_ready', 'attendance_marked', 'system')) NOT NULL,
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    related_entity_type TEXT,
    related_entity_id INTEGER,
    is_read BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- ==============================================
-- SYSTEM SETTINGS TABLE
-- ==============================================
CREATE TABLE system_settings (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER NOT NULL,
    setting_key TEXT NOT NULL,
    setting_value TEXT,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(user_id, setting_key)
);

-- ==============================================
-- AUDIT LOG TABLE
-- ==============================================
CREATE TABLE audit_log (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER,
    entity_type TEXT NOT NULL,
    entity_id INTEGER NOT NULL,
    action TEXT NOT NULL,
    old_values TEXT, -- JSON string
    new_values TEXT, -- JSON string
    ip_address TEXT,
    user_agent TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

-- ==============================================
-- LECTURERS TABLE
-- ==============================================
CREATE TABLE lecturers (
    id INTEGER PRIMARY KEY ,
    user_id INTEGER NOT NULL,
    university_email TEXT UNIQUE,
    first_line_comp_complete BOOLEAN DEFAULT FALSE,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- ==============================================
-- STUDENTS TABLE
-- ==============================================
CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL,
    student_number TEXT UNIQUE NOT NULL,
    student_email TEXT UNIQUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);


-- ==============================================
-- MODULES TABLE
-- ==============================================
CREATE TABLE modules (
    id INTEGER PRIMARY KEY,
    module_code TEXT NOT NULL,
    module_title TEXT,
    description TEXT,
    term_year TEXT,
    lecturer_id INTEGER,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (lecturer_id) REFERENCES users(id) ON DELETE SET NULL
);

ALTER TABLE modules ADD COLUMN credits INTEGER DEFAULT 0;

UPDATE modules
SET credits = CASE
    WHEN module_code LIKE 'PHYS%' THEN 120
    WHEN module_code LIKE 'CS%' THEN 180
    WHEN module_code LIKE 'MATH%' THEN 160
    ELSE 100
END;




-- ==============================================
-- MODULE ENROLLMENTS TABLE (Students enrolled in modules)
-- ==============================================
CREATE TABLE module_enrollments (
    id INTEGER PRIMARY KEY,
    module_id INTEGER NOT NULL,
    student_id INTEGER NOT NULL,
    enrolled_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(module_id, student_id),
    FOREIGN KEY (module_id) REFERENCES modules(id) ON DELETE CASCADE,
    FOREIGN KEY (student_id) REFERENCES students(id) ON DELETE CASCADE
);

-- ==============================================
-- CLASSROOMS TABLE
-- ==============================================
CREATE TABLE classrooms (
    id INTEGER PRIMARY KEY,
    module_id INTEGER NOT NULL,
    building_name TEXT NOT NULL,
    room_number TEXT NOT NULL,
    latitude DECIMAL(10,8),
    longitude DECIMAL(11,8),
    allowed_radius_meters INTEGER DEFAULT 50,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (module_id) REFERENCES modules(id) ON DELETE CASCADE
);


-- ==============================================
-- SESSIONS TABLE
-- ==============================================
CREATE TABLE sessions (
    id INTEGER PRIMARY KEY,
    module_id INTEGER NOT NULL,
    classroom_id INTEGER NOT NULL,
    lecturer_id INTEGER NOT NULL, -- ✅ New field to link directly to lecturer
    session_name TEXT,
    session_date DATE NOT NULL,
    start_time TIME NOT NULL,
    end_time TIME NOT NULL,
    max_attendees INTEGER,
    is_recurring BOOLEAN DEFAULT FALSE,
    recurrence_pattern TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (module_id) REFERENCES modules(id) ON DELETE CASCADE,
    FOREIGN KEY (classroom_id) REFERENCES classrooms(id) ON DELETE CASCADE,
    FOREIGN KEY (lecturer_id) REFERENCES users(id) ON DELETE CASCADE -- ✅ link to users.id
);


-- ==============================================
-- SESSION INSTANCES TABLE (For recurring sessions)
-- ==============================================
CREATE TABLE session_instances (
    id INTEGER PRIMARY KEY ,
    session_id INTEGER NOT NULL,
    qr_token TEXT UNIQUE,
    qr_generated_at TIMESTAMP,
    qr_expires_at TIMESTAMP,
    session_status TEXT CHECK (session_status IN ('scheduled', 'active', 'ended')) DEFAULT 'scheduled',
    started_at TIMESTAMP,
    ended_at TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
);

-- ==============================================
-- ATTENDANCE RECORDS TABLE
-- ==============================================
CREATE TABLE attendance_records (
    id INTEGER PRIMARY KEY,
    session_instance_id INTEGER NOT NULL,
    student_id INTEGER NOT NULL,
    module_id INTEGER,  -- ✅ direct reference to the module for faster stats

    attendance_status TEXT CHECK (
        attendance_status IN ('present', 'absent', 'excused', 'pending_review')
    ) DEFAULT 'present',

    marked_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    marked_by_type TEXT CHECK (marked_by_type IN ('student', 'lecturer')),
    marked_by_user_id INTEGER,
    check_in_latitude DECIMAL(10,8),
    check_in_longitude DECIMAL(11,8),
    manual_reason TEXT,

    FOREIGN KEY (session_instance_id) REFERENCES session_instances(id) ON DELETE CASCADE,
    FOREIGN KEY (student_id) REFERENCES students(id) ON DELETE CASCADE,
    FOREIGN KEY (marked_by_user_id) REFERENCES users(id),
    FOREIGN KEY (module_id) REFERENCES modules(id) ON DELETE CASCADE  -- ✅ new link
);


-- ==============================================
-- ABSENCE SUBMISSIONS TABLE
-- ==============================================
CREATE TABLE absence_submissions (
    id INTEGER PRIMARY KEY ,
    attendance_record_id INTEGER NOT NULL,
    student_id INTEGER NOT NULL,
    reason TEXT NOT NULL,
    supporting_document_url TEXT,
    supporting_document_type TEXT,
    supporting_document_size INTEGER,
    submission_status TEXT CHECK (submission_status IN ('pending', 'approved', 'rejected', 'more_info_required')) DEFAULT 'pending',
    reviewed_by INTEGER,
    reviewed_at TIMESTAMP,
    reviewer_notes TEXT,
    submitted_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (attendance_record_id) REFERENCES attendance_records(id) ON DELETE CASCADE,
    FOREIGN KEY (student_id) REFERENCES students(id) ON DELETE CASCADE,
    FOREIGN KEY (reviewed_by) REFERENCES users(id)
);

-- ==============================================
-- TOKEN TABLE
-- ==============================================
CREATE TABLE token (
    id INTEGER PRIMARY KEY,
    token TEXT NOT NULL,
    user_id INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- ==============================================
-- INDEXES FOR PERFORMANCE
-- ==============================================

-- Users indexes
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_user_type ON users(user_type);

-- Verification codes indexes
CREATE INDEX idx_verification_codes_user_id ON verification_codes(user_id);
CREATE INDEX idx_verification_codes_code ON verification_codes(code);

-- Device tokens indexes
CREATE INDEX idx_device_tokens_user_id ON device_tokens(user_id);

-- Notifications indexes
CREATE INDEX idx_notifications_user_id ON notifications(user_id);
CREATE INDEX idx_notifications_type ON notifications(notification_type);

-- System settings indexes
CREATE INDEX idx_system_settings_user_key ON system_settings(user_id, setting_key);

-- Audit log indexes
CREATE INDEX idx_audit_log_entity ON audit_log(entity_type, entity_id);
CREATE INDEX idx_audit_log_user ON audit_log(user_id);

-- Students indexes
CREATE INDEX idx_students_user_id ON students(user_id);
CREATE INDEX idx_students_student_number ON students(student_number);

-- Lecturers indexes
CREATE INDEX idx_lecturers_user_id ON lecturers(user_id);

-- Modules indexes
CREATE INDEX idx_modules_lecturer_id ON modules(lecturer_id);
CREATE INDEX idx_modules_module_code ON modules(module_code);

-- Module enrollments indexes
CREATE INDEX idx_module_enrollments ON module_enrollments(module_id, student_id);

-- Classrooms indexes
CREATE INDEX idx_classrooms_module_id ON classrooms(module_id);

-- Sessions indexes
CREATE INDEX idx_sessions_module_id ON sessions(module_id);
CREATE INDEX idx_sessions_date ON sessions(session_date);

-- Session instances indexes
CREATE INDEX idx_session_instances_session_id ON session_instances(session_id);
CREATE INDEX idx_session_instances_qr_token ON session_instances(qr_token);

-- Attendance records indexes
CREATE INDEX idx_attendance_records_session ON attendance_records(session_instance_id);
CREATE INDEX idx_attendance_records_student ON attendance_records(student_id);
CREATE INDEX idx_attendance_records_status ON attendance_records(attendance_status);

-- Absence submissions indexes
CREATE INDEX idx_absence_submissions_attendance_record_id ON absence_submissions(attendance_record_id);
CREATE INDEX idx_absence_submissions_student_id ON absence_submissions(student_id);
CREATE INDEX idx_absence_submissions_status ON absence_submissions(submission_status);