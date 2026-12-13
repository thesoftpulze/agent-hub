use laravel::console::{Console, command};
use laravel::hash::MAX_PASSWORD_BYTES;
use laravel::prelude::*;

use crate::access::{Access, MIN_PASSWORD_LENGTH};

/// Set the password for signing in, and sign out every browser.
#[command("password")]
pub async fn set_password(access: Inject<Access>, console: &mut Console) -> laravel::Result<()> {
    let password = console
        .password("New password")
        .required(true)
        .validate(|password: &String| check(password))
        .await?;
    let repeated = console.password("Repeat it").required(true).await?;
    if password != repeated {
        return Err(laravel::Error::msg("the passwords are different"));
    }
    access.set_password(&password).await?;
    console.success("Password saved.");
    Ok(())
}

fn check(password: &str) -> Result<(), String> {
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        Err(format!("Use at least {MIN_PASSWORD_LENGTH} characters."))
    } else if password.len() > MAX_PASSWORD_BYTES {
        Err(format!("Use at most {MAX_PASSWORD_BYTES} bytes."))
    } else {
        Ok(())
    }
}
