use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, ParamSegment
};

// Import components from the components module
use crate::components::{PageFooter, ModulePage, UpComing, QrBigger, AttendancePage, AttendanceChart, ModuleAttendancePage, LoginPage, StudentAttendancePage, DayAttendancePage, CreateAccountPage, EditModulePage, ResetPasswordPage, ProfilePage};
use crate::components::lecturer_agenda::LecturerAgenda;
use crate::components::{LandingPage, LocationPermissionPage, LecturerOtpVerification, StudentDetailsPage, StudentDetailsConfirmation, StudentLoginPage, StudentModulePage, StudentProfilePage, StudentResetPasswordPage, StudentSpecificModulePage, StudentUploadNotePage, StudentUploadClassPage, TermsOfService, StudentCreateAccountPage, StudentOtpVerification};



pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <Stylesheet id="main" href="/styles/main.css"/>
                <Stylesheet id="navigation" href="/styles/navigation.css"/>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}



#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text="Welcome to Leptos"/>
        
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    // Add this as the first route to make / open LoginPage
                    <Route path=StaticSegment("/") view=LoginPage/>
                    <Route path=StaticSegment("/login") view=LoginPage/>
                    <Route path=StaticSegment("/modules") view=ModulePage/>
                    <Route path=StaticSegment("/reset-password") view=ResetPasswordPage/>
                    <Route path=StaticSegment("/attendance") view=AttendancePage/>
                    <Route
                        path=(StaticSegment("/attendance"), ParamSegment("module_code"))
                        view=ModuleAttendancePage
                    />
                    <Route
                        path=(StaticSegment("/attendance"), ParamSegment("module_code"), StaticSegment("student"), ParamSegment("student_id"))
                        view=StudentAttendancePage
                    />
                    <Route
                        path=(StaticSegment("/attendance"), ParamSegment("module_code"), StaticSegment("day"), ParamSegment("date"))
                        view=DayAttendancePage
                    />
                    <Route path=StaticSegment("/calendar") view=LecturerAgenda/>
                    <Route path=StaticSegment("/create-account") view=CreateAccountPage/>
                    <Route
                        path=(StaticSegment("/edit_module"), ParamSegment("module_code"))
                        view=EditModulePage
                    />                    <Route path=StaticSegment("/up_coming") view=UpComing/>
                    <Route path=(StaticSegment("/up_coming"), ParamSegment("session_id")) view=UpComing/>
                    <Route path=StaticSegment("/qr_bigger") view=QrBigger/>
                    <Route path=StaticSegment("/attendance_chart") view=AttendanceChart/>
                    <Route path=StaticSegment("/landing") view=LandingPage/>
                    <Route path=StaticSegment("location_permission_page") view=LocationPermissionPage/>
                    <Route path=StaticSegment("student_details_page") view=StudentDetailsPage/>
                    <Route path=StaticSegment("student_details_confirmation") view=StudentDetailsConfirmation/>
                    <Route path=StaticSegment("student_login_page") view=StudentLoginPage/>
                    <Route path=StaticSegment("student_module_page") view=StudentModulePage/>
                    <Route path=StaticSegment("student_profile_page") view=StudentProfilePage/>
                    <Route path=StaticSegment("student_reset_password_page") view=StudentResetPasswordPage/>
                    <Route path=StaticSegment("student_specific_module_page") view=StudentSpecificModulePage/>
                    <Route path=StaticSegment("student_upload_note_page") view=StudentUploadNotePage/>
                    <Route path=StaticSegment("student_upload_class_page") view=StudentUploadClassPage/>
                    <Route path=StaticSegment("student_create_account") view=StudentCreateAccountPage/>
                    <Route path=StaticSegment("terms_of_services") view=TermsOfService/>
                    <Route path=StaticSegment("student_otp_page") view=StudentOtpVerification/>
                    <Route path=StaticSegment("/profile") view=ProfilePage/>
                    <Route path=StaticSegment("lecturer_otp_page") view=LecturerOtpVerification/>
                </Routes>
            </main>
            <PageFooter />
        </Router>
    }
}