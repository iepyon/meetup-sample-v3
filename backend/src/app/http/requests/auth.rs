use super::rules::{
    NAME_MAX_CHARS, required_email, required_new_password, required_password, required_string,
};
use super::{FormRequest, RequestInput, form_request};
use crate::app::exceptions::ApiResult;
use crate::domain::account::Email;

/// POST /auth/register
pub struct RegisterRequest {
    pub name: String,
    pub email: Email,
    pub password: String,
}

impl FormRequest for RegisterRequest {
    const HAS_BODY: bool = true;

    fn validate(input: &RequestInput) -> ApiResult<Self> {
        let body = input.json()?;
        Ok(Self {
            name: required_string(&body, "name", 1, NAME_MAX_CHARS)?,
            email: required_email(&body, "email")?,
            password: required_new_password(&body, "password")?,
        })
    }
}

/// POST /auth/login
pub struct LoginRequest {
    pub email: Email,
    pub password: String,
}

impl FormRequest for LoginRequest {
    const HAS_BODY: bool = true;

    fn validate(input: &RequestInput) -> ApiResult<Self> {
        let body = input.json()?;
        Ok(Self {
            email: required_email(&body, "email")?,
            password: required_password(&body, "password")?,
        })
    }
}

form_request!(RegisterRequest, LoginRequest);
