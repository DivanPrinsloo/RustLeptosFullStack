THIS FILE INSTRUCTS A USER ON HOW TO RUN OUR WEB APP

Attendify is a web-based student attendance management system built with Rust, using Leptos for the frontend, Axum for the backend, and SQLite/SQLx for data persistence.
It allows lecturers to manage classes, view sessions, and track attendance — while students can scan a QR code, track their attendance through a specific location and upload absence notes.

Features:
Lecturer - Secure login authentication, Create account functionality, Reset password functionality, Create and edit modules, Generate session QR codes, Track student attendance, Create classes and Edit and manage their profile. 

Student - Scan the session QR code, allow location permission, Secure login authentication, View a list of upcoming and past modules to upload absence notes to. 

System - Live  data stored using SQLx and SQLite, Server side rendering and Client side rendering via Leptos, Server functions in the routes/auth.rs and LocalStorage based session management (storing user email and name). 

SETUP INSTRUCTIONS:

Open VS Studio and clone git repository at: https://github.com/suinformatics-binfhons-2025/dev-project-attendify-2025.git

Install Rust dependencies
Install Cargo leptos dependencies
Install SQLx dependencies
Install SQLite
Then cd into dev-rust-project in your branch or main and run cargo leptos watch

The web app can run in any browser by running cargo leptos watch, just open the web page address (127.0.0.1:4000). However use Firefox in order to access the student location permission page as other browsers have constraint restrictions on location. 

The QR code is currently running of a specific IP address. Run the web app of a private wifi or personal hotspot. In order to scan this QR code and to make it work you need to modify the up_coming.rs and qr_bigger.rs to the IP address your private wifi or hotspot is running off. This will enable the QR code to change according to that specific IP address. 

To login as a lecturer, use any lecturer credentials located in the dev.db/users file in the code. Eg. dr.brown@university.ac.za…password123.
To log in as a student use any student credentials located in the dev.db/users file in the code. Eg. John.doe@student.ac.za…password123.

The location permission page contains specific longitude and latitude coordinates which are set a specific location, as well as a perimeter radius. These can manually be changed just according to the lecturers location and the perimeter they wish to set.