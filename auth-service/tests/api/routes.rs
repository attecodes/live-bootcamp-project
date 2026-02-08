use crate::helpers::TestApp;

// Tokio's test macro is used to run the test in an async environment
#[tokio::test]
async fn root_returns_auth_ui() {
    let app = TestApp::new().await;

    let response = app.get_root().await;

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}

#[tokio::test]
async fn signup_test() {
    let app = TestApp::new().await;

    let response = app.signup("testuser", "testpassword").await;

    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
#[tokio::test]
async fn login_test() {
    let app = TestApp::new().await;

    let response = app.login("testuser", "testpassword").await;

    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
#[tokio::test]
async fn logout_test() {
    let app = TestApp::new().await;

    let response = app.logout().await;

    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
#[tokio::test]
async fn verify_2fa_test() {
    let app = TestApp::new().await;
    let ref response = app.verify_2fa("testuser", "123456").await;
    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
#[tokio::test]
async fn verify_token_test() {
    let app = TestApp::new().await;
    let ref response = app.verify_token("testtoken").await;
    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
