use leptos::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentUser {
    pub first_name: String,
    pub surname: String,
    pub user_type: String,
    pub email: String,
}

#[derive(Clone, Copy)]
pub struct AuthContext {
    pub current_user: ReadSignal<Option<CurrentUser>>,
    pub set_current_user: WriteSignal<Option<CurrentUser>>,
}

pub fn provide_auth_context() -> AuthContext {
    let (current_user, set_current_user) = signal::<Option<CurrentUser>>(None);
    
    let auth_context = AuthContext {
        current_user,
        set_current_user,
    };
    
    provide_context(auth_context);
    auth_context
}

pub fn use_auth_context() -> AuthContext {
    expect_context::<AuthContext>()
}

pub fn login_user(user: CurrentUser) {
    let auth = use_auth_context();
    auth.set_current_user.set(Some(user));
}

pub fn logout_user() {
    let auth = use_auth_context();
    auth.set_current_user.set(None);
}
