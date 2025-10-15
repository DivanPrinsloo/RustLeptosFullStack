-- ==============================================
-- ATTENDIFY POPULATION SCRIPT (ORDER FIXED)
-- ==============================================

PRAGMA foreign_keys = ON;

-- ==============================================
-- 1️⃣ USERS (base table)
-- ==============================================
INSERT INTO users (user_type, first_name, surname, email, password_hash, is_verified)
VALUES 
('student', 'John', 'Doe', 'john.doe@student.ac.za', 'password123', TRUE),
('student', 'Jane', 'Smith', 'jane.smith@student.ac.za', 'password123', TRUE),
('student', 'Mike', 'Wilson', 'mike.wilson@student.ac.za', 'password123', TRUE),
('lecturer', 'Robert', 'Brown', 'dr.brown@university.ac.za', 'password123', TRUE),
('lecturer', 'Sarah', 'Davis', 'prof.davis@university.ac.za', 'password123', TRUE),
('lecturer', 'Maria', 'Garcia', 'dr.garcia@university.ac.za', 'password123', TRUE);

-- ==============================================
-- 2️⃣ ADDITIONAL STUDENTS (more users)
-- ==============================================
INSERT INTO users (user_type, first_name, surname, email, password_hash, is_verified)
VALUES 
('student', 'Alex', 'Johnson', 'alex.johnson@student.ac.za', 'password123', TRUE),
('student', 'Emily', 'Parker', 'emily.parker@student.ac.za', 'password123', TRUE),
('student', 'Liam', 'Anderson', 'liam.anderson@student.ac.za', 'password123', TRUE),
('student', 'Sophia', 'Martinez', 'sophia.martinez@student.ac.za', 'password123', TRUE),
('student', 'Ethan', 'Roberts', 'ethan.roberts@student.ac.za', 'password123', TRUE),
('student', 'Ava', 'Taylor', 'ava.taylor@student.ac.za', 'password123', TRUE),
('student', 'Noah', 'Clark', 'noah.clark@student.ac.za', 'password123', TRUE),
('student', 'Olivia', 'Hall', 'olivia.hall@student.ac.za', 'password123', TRUE),
('student', 'William', 'Young', 'william.young@student.ac.za', 'password123', TRUE),
('student', 'Isabella', 'Lewis', 'isabella.lewis@student.ac.za', 'password123', TRUE),
('student', 'Mason', 'Walker', 'mason.walker@student.ac.za', 'password123', TRUE),
('student', 'Mia', 'Allen', 'mia.allen@student.ac.za', 'password123', TRUE),
('student', 'Lucas', 'King', 'lucas.king@student.ac.za', 'password123', TRUE),
('student', 'Charlotte', 'Wright', 'charlotte.wright@student.ac.za', 'password123', TRUE),
('student', 'James', 'Scott', 'james.scott@student.ac.za', 'password123', TRUE),
('student', 'Amelia', 'Green', 'amelia.green@student.ac.za', 'password123', TRUE),
('student', 'Benjamin', 'Adams', 'benjamin.adams@student.ac.za', 'password123', TRUE),
('student', 'Harper', 'Nelson', 'harper.nelson@student.ac.za', 'password123', TRUE),
('student', 'Elijah', 'Hill', 'elijah.hill@student.ac.za', 'password123', TRUE),
('student', 'Ella', 'Baker', 'ella.baker@student.ac.za', 'password123', TRUE),
('student', 'Logan', 'Carter', 'logan.carter@student.ac.za', 'password123', TRUE),
('student', 'Grace', 'Mitchell', 'grace.mitchell@student.ac.za', 'password123', TRUE),
('student', 'Daniel', 'Perez', 'daniel.perez@student.ac.za', 'password123', TRUE),
('student', 'Abigail', 'Robinson', 'abigail.robinson@student.ac.za', 'password123', TRUE),
('student', 'Henry', 'Turner', 'henry.turner@student.ac.za', 'password123', TRUE),
('student', 'Chloe', 'Phillips', 'chloe.phillips@student.ac.za', 'password123', TRUE),
('student', 'Matthew', 'Campbell', 'matthew.campbell@student.ac.za', 'password123', TRUE),
('student', 'Evelyn', 'Parker', 'evelyn.parker@student.ac.za', 'password123', TRUE),
('student', 'Sebastian', 'Evans', 'sebastian.evans@student.ac.za', 'password123', TRUE),
('student', 'Victoria', 'Edwards', 'victoria.edwards@student.ac.za', 'password123', TRUE);

-- ==============================================
-- 3️⃣ STUDENTS
-- ==============================================
INSERT INTO students (user_id, student_number, student_email)
SELECT id, printf('STU%03d', id), email
FROM users
WHERE user_type = 'student';

-- ==============================================
-- 4️⃣ LECTURERS
-- ==============================================
INSERT INTO lecturers (user_id, university_email, first_line_comp_complete)
VALUES 
(4, 'dr.brown@university.ac.za', TRUE),
(5, 'prof.davis@university.ac.za', TRUE),
(6, 'dr.garcia@university.ac.za', FALSE);

-- ==============================================
-- 5️⃣ MODULES
-- ==============================================
INSERT INTO modules (lecturer_id, module_code, module_title)
VALUES
(4, 'CS101', 'Computer Science 101'),
(4, 'CS102', 'Computer Science 102'),
(4, 'CS103', 'Computer Science 103'),
(4, 'CS104', 'Computer Science 104'),
(5, 'MATH101', 'Mathematics 101'),
(5, 'MATH102', 'Mathematics 102'),
(5, 'MATH103', 'Mathematics 103'),
(5, 'MATH104', 'Mathematics 104'),
(6, 'PHYS101', 'Physics 101'),
(6, 'PHYS102', 'Physics 102'),
(6, 'PHYS103', 'Physics 103'),
(6, 'PHYS104', 'Physics 104');

-- ==============================================
-- 6️⃣ CLASSROOMS
-- ==============================================
INSERT INTO classrooms (module_id, building_name, room_number, latitude, longitude, allowed_radius_meters)
VALUES
(1, 'Innovation Hall', 'IH-201', -26.2045, 28.0477, 60),
(2, 'Engineering Block', 'EB-310', -26.2046, 28.0478, 50),
(3, 'Science Wing', 'SW-105', -26.2047, 28.0479, 50),
(4, 'Science Wing', 'SW-106', -26.2048, 28.0480, 50),
(5, 'Math Building', 'MB-202', -26.2049, 28.0481, 50),
(6, 'Physics Lab', 'PL-104', -26.2050, 28.0482, 50),
(7, 'Physics Lab', 'PL-105', -26.2051, 28.0483, 50),
(8, 'Physics Hall', 'PH-301', -26.2052, 28.0484, 50);

-- ==============================================
-- 7️⃣ SESSIONS
-- ==============================================
-- 🧑‍🏫 Dr. Robert Brown
INSERT INTO sessions (module_id, classroom_id, lecturer_id, session_name, session_date, start_time, end_time, max_attendees, is_recurring)
VALUES
(1, 1, 4, 'CS101 Lecture 1', '2025-01-15', '09:00:00', '10:30:00', 30, FALSE),
(2, 2, 4, 'CS102 Lecture', '2025-01-17', '09:00:00', '10:30:00', 30, FALSE),
(3, 3, 4, 'CS103 Practical', '2025-01-20', '13:00:00', '15:00:00', 20, TRUE),
(4, 4, 4, 'CS104 Lab', '2025-01-21', '14:00:00', '16:00:00', 20, TRUE);

-- 🧑‍🏫 Prof. Sarah Davis
INSERT INTO sessions (module_id, classroom_id, lecturer_id, session_name, session_date, start_time, end_time, max_attendees, is_recurring)
VALUES
(5, 5, 5, 'MATH101 Lecture', '2025-01-16', '08:30:00', '10:00:00', 40, FALSE),
(6, 5, 5, 'MATH102 Lecture', '2025-01-19', '09:00:00', '10:30:00', 30, FALSE),
(7, 6, 5, 'MATH103 Practical', '2025-01-20', '13:30:00', '15:00:00', 25, FALSE),
(8, 7, 5, 'MATH104 Seminar', '2025-01-22', '11:00:00', '12:30:00', 20, FALSE);

-- 🧑‍🏫 Dr. Maria Garcia
INSERT INTO sessions (module_id, classroom_id, lecturer_id, session_name, session_date, start_time, end_time, max_attendees, is_recurring)
VALUES
(9, 6, 6, 'PHYS101 Lecture', '2025-01-17', '09:00:00', '10:30:00', 35, FALSE),
(10, 6, 6, 'PHYS102 Lecture', '2025-01-20', '10:00:00', '11:30:00', 35, FALSE),
(11, 7, 6, 'PHYS103 Tutorial', '2025-01-21', '13:00:00', '14:00:00', 25, FALSE),
(12, 8, 6, 'PHYS104 Lecture', '2025-01-22', '09:00:00', '10:00:00', 30, FALSE);

-- ==============================================
-- 8️⃣ SESSION INSTANCES
-- ==============================================
INSERT INTO session_instances (session_id, qr_token, qr_generated_at, qr_expires_at, session_status)
VALUES
(1, 'QR_CS101_20250115_0900', '2025-01-15 08:45:00', '2025-01-15 10:45:00', 'ended'),
(2, 'QR_CS102_20250117_0900', '2025-01-17 08:45:00', '2025-01-17 10:45:00', 'ended'),
(5, 'QR_MATH101_20250116_0830', '2025-01-16 08:15:00', '2025-01-16 10:15:00', 'ended'),
(9, 'QR_PHYS101_20250117_0900', '2025-01-17 08:45:00', '2025-01-17 10:45:00', 'active');

-- ==============================================
-- 9️⃣ MODULE ENROLLMENTS
-- ==============================================
WITH all_students AS (
    SELECT id AS student_id FROM students
),
all_modules AS (
    SELECT id AS module_id FROM modules
)
INSERT INTO module_enrollments (module_id, student_id)
SELECT m.module_id, s.student_id
FROM all_students s
JOIN all_modules m ON (s.student_id + m.module_id) % 3 = 0;

-- ==============================================
-- 🔟 ATTENDANCE RECORDS
-- ==============================================
-- ==============================================
-- 🔟 ATTENDANCE RECORDS (Expanded for Charts)
-- ==============================================

-- Remove any existing attendance (safe for re-run)
DELETE FROM attendance_records;

-- Generate realistic attendance across all modules and sessions
INSERT INTO attendance_records 
(session_instance_id, student_id, module_id, attendance_status, marked_by_type, marked_by_user_id, check_in_latitude, check_in_longitude)
VALUES
-- 🧑‍🏫 CS101 – Session Instance 1
(1, 1, 1, 'present', 'student', 1, -26.2041, 28.0473),
(1, 2, 1, 'present', 'student', 2, -26.2041, 28.0473),
(1, 3, 1, 'absent', 'lecturer', 4, NULL, NULL),
(1, 4, 1, 'present', 'student', 4, -26.2041, 28.0473),
(1, 5, 1, 'excused', 'lecturer', 4, NULL, NULL),
(1, 6, 1, 'present', 'student', 6, -26.2041, 28.0473),
(1, 7, 1, 'present', 'student', 7, -26.2041, 28.0473),
(1, 8, 1, 'present', 'student', 8, -26.2041, 28.0473),
(1, 9, 1, 'pending_review', 'lecturer', 4, NULL, NULL),
(1, 10, 1, 'present', 'student', 10, -26.2041, 28.0473),

-- 🧑‍🏫 CS102 – Session Instance 2
(2, 1, 2, 'present', 'student', 1, -26.2042, 28.0474),
(2, 2, 2, 'present', 'student', 2, -26.2042, 28.0474),
(2, 3, 2, 'present', 'student', 3, -26.2042, 28.0474),
(2, 4, 2, 'absent', 'lecturer', 4, NULL, NULL),
(2, 5, 2, 'excused', 'lecturer', 4, NULL, NULL),
(2, 6, 2, 'present', 'student', 6, -26.2042, 28.0474),
(2, 7, 2, 'present', 'student', 7, -26.2042, 28.0474),
(2, 8, 2, 'present', 'student', 8, -26.2042, 28.0474),
(2, 9, 2, 'present', 'student', 9, -26.2042, 28.0474),

-- 🧮 MATH101 – Session Instance 3
(3, 1, 5, 'present', 'student', 1, -26.2049, 28.0481),
(3, 2, 5, 'absent', 'lecturer', 5, NULL, NULL),
(3, 3, 5, 'present', 'student', 3, -26.2049, 28.0481),
(3, 4, 5, 'excused', 'lecturer', 5, NULL, NULL),
(3, 5, 5, 'present', 'student', 5, -26.2049, 28.0481),
(3, 6, 5, 'present', 'student', 6, -26.2049, 28.0481),
(3, 7, 5, 'present', 'student', 7, -26.2049, 28.0481),
(3, 8, 5, 'pending_review', 'lecturer', 5, NULL, NULL),
(3, 9, 5, 'present', 'student', 9, -26.2049, 28.0481),
(3, 10, 5, 'present', 'student', 10, -26.2049, 28.0481),

-- 🔬 PHYS101 – Session Instance 4
(4, 1, 9, 'present', 'student', 1, -26.2050, 28.0482),
(4, 2, 9, 'present', 'student', 2, -26.2050, 28.0482),
(4, 3, 9, 'present', 'student', 3, -26.2050, 28.0482),
(4, 4, 9, 'absent', 'lecturer', 6, NULL, NULL),
(4, 5, 9, 'present', 'student', 5, -26.2050, 28.0482),
(4, 6, 9, 'present', 'student', 6, -26.2050, 28.0482),
(4, 7, 9, 'excused', 'lecturer', 6, NULL, NULL),
(4, 8, 9, 'present', 'student', 8, -26.2050, 28.0482),
(4, 9, 9, 'present', 'student', 9, -26.2050, 28.0482),
(4, 10, 9, 'pending_review', 'lecturer', 6, NULL, NULL),
(4, 11, 9, 'present', 'student', 11, -26.2050, 28.0482);
-- ==============================================
-- 1️⃣1️⃣ NOTIFICATIONS
-- ==============================================
INSERT INTO notifications (user_id, notification_type, title, message, is_read)
VALUES
(1, 'qr_generated', 'QR Code Ready', 'QR code for CS101 Lecture 1 is now available', TRUE),
(2, 'attendance_marked', 'Attendance Confirmed', 'Your attendance for CS101 has been recorded', TRUE),
(4, 'system', 'Welcome', 'Welcome to the Attendify system', FALSE);

-- ==============================================
-- 1️⃣2️⃣ VERIFICATION CODES
-- ==============================================
INSERT INTO verification_codes (user_id, code, code_type, expires_at)
VALUES
(1, '123456', 'email_verification', '2025-01-20 23:59:59'),
(4, '789012', 'password_reset', '2025-01-19 12:00:00');

-- ==============================================
-- 1️⃣3️⃣ SYSTEM SETTINGS
-- ==============================================
INSERT INTO system_settings (user_id, setting_key, setting_value)
VALUES
(1, 'notifications_enabled', 'true'),
(1, 'location_tracking', 'true'),
(4, 'auto_generate_qr', 'true');