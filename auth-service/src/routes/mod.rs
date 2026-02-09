// Route handler modules live in individual files.
mod login;
mod logout;
mod signup;
mod verify_2fa;
mod verify_token;

// Re-export handlers so callers can use routes::login, routes::signup, etc.
pub use login::*;
pub use logout::*;
pub use signup::*;
pub use verify_2fa::*;
pub use verify_token::*;
