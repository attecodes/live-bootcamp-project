use crate::helpers::TestApp;

#[tokio::test]
async fn signup_test() {
    let app = TestApp::new().await;

    let response = app.signup("testuser", "testpassword").await;

    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
