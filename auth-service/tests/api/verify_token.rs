use crate::helpers::TestApp;

#[tokio::test]
async fn verify_token_test() {
    let app = TestApp::new().await;
    let ref response = app.verify_token("testtoken").await;
    assert_eq!(response.status().as_u16(), 200);
    // assert_eq!(response.headers().get("content-type").unwrap(), "text/html");
}
