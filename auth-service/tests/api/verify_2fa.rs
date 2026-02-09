use crate::helpers::TestApp;

#[tokio::test]
async fn verify_2fa_test() {
    let app = TestApp::new().await;
    let ref response = app.verify_2fa("testuser", "123456").await;
    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
