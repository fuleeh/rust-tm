mod common;

use common::{clean_db, setup};
use reqwest::Client;
use serde_json::{json, Value};

async fn signup(client: &Client, base: &str, username: &str, password: &str) -> reqwest::Response {
    client
        .post(format!("{}/auth/signup", base))
        .json(&json!({ "username": username, "password": password }))
        .send()
        .await
        .unwrap()
}

async fn signin(client: &Client, base: &str, username: &str, password: &str) -> reqwest::Response {
    client
        .post(format!("{}/auth/signin", base))
        .json(&json!({ "username": username, "password": password }))
        .send()
        .await
        .unwrap()
}

// ─── Auth Tests ──────────────────────────────────────────────────────────────

#[tokio::test]
async fn auth_e2e() {
    let (base, pool) = setup().await;
    clean_db(&pool).await;
    let client = Client::new();

    // POST /auth/signup - creates a user
    let res = signup(&client, &base, "newuser", "StrongPass1!").await;
    assert_eq!(res.status(), 201);

    clean_db(&pool).await;

    // POST /auth/signup - rejects duplicate username
    signup(&client, &base, "dupuser", "StrongPass1!").await;
    let res = signup(&client, &base, "dupuser", "StrongPass1!").await;
    assert_eq!(res.status(), 409);

    clean_db(&pool).await;

    // POST /auth/signup - rejects weak password (too short → 422 from serde)
    let res = signup(&client, &base, "test", "short").await;
    assert!(res.status() == 400 || res.status() == 422);

    // POST /auth/signin - returns a token
    signup(&client, &base, "signintest", "StrongPass1!").await;
    let res = signin(&client, &base, "signintest", "StrongPass1!").await;
    assert_eq!(res.status(), 201);
    let body: Value = res.json().await.unwrap();
    assert!(body.get("accessToken").and_then(|v| v.as_str()).is_some());

    clean_db(&pool).await;

    // POST /auth/signin - rejects wrong password
    signup(&client, &base, "wrongpw", "StrongPass1!").await;
    let res = signin(&client, &base, "wrongpw", "WrongPass1!").await;
    assert_eq!(res.status(), 401);

    clean_db(&pool).await;

    // POST /auth/signin - rejects non-existent user
    let res = signin(&client, &base, "nobody", "SomePass1!").await;
    assert_eq!(res.status(), 401);

    clean_db(&pool).await;
}

// ─── Tasks - Authorization Tests ─────────────────────────────────────────────

#[tokio::test]
async fn tasks_auth_e2e() {
    let (base, pool) = setup().await;
    clean_db(&pool).await;
    let client = Client::new();

    // GET /tasks - rejects without token
    let res = client.get(format!("{}/tasks", base)).send().await.unwrap();
    assert_eq!(res.status(), 401);

    // POST /tasks - rejects without token
    let res = client
        .post(format!("{}/tasks", base))
        .json(&json!({ "title": "x", "description": "y" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);

    // GET /tasks/:id - rejects without token
    let res = client
        .get(format!("{}/tasks/some-id", base))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);

    // PATCH /tasks/:id/status - rejects without token
    let res = client
        .patch(format!("{}/tasks/some-id/status", base))
        .json(&json!({ "status": "DONE" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);

    // DELETE /tasks/:id - rejects without token
    let res = client
        .delete(format!("{}/tasks/some-id", base))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);

    // rejects fake token
    let res = client
        .get(format!("{}/tasks", base))
        .header("Authorization", "Bearer fake-token")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);

    clean_db(&pool).await;
}

// ─── Tasks - CRUD & Ownership Tests ─────────────────────────────────────────

#[tokio::test]
async fn tasks_crud_e2e() {
    let (base, pool) = setup().await;
    clean_db(&pool).await;
    let client = Client::new();

    // Create two users
    signup(&client, &base, "crud_alice", "StrongPass1!").await;
    let res1 = signin(&client, &base, "crud_alice", "StrongPass1!").await;
    let token1: Value = res1.json().await.unwrap();
    let token1 = token1["accessToken"].as_str().unwrap().to_string();

    signup(&client, &base, "crud_bob", "StrongPass2@").await;
    let res2 = signin(&client, &base, "crud_bob", "StrongPass2@").await;
    let token2: Value = res2.json().await.unwrap();
    let token2 = token2["accessToken"].as_str().unwrap().to_string();

    let auth1 = || format!("Bearer {}", token1);
    let auth2 = || format!("Bearer {}", token2);

    // POST /tasks - creates a task
    let res = client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "My Task", "description": "My Desc" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 201);
    let task: Value = res.json().await.unwrap();
    assert!(task["id"].as_str().is_some());
    assert_eq!(task["title"], "My Task");
    assert_eq!(task["description"], "My Desc");
    assert_eq!(task["status"], "OPEN");

    // GET /tasks - returns only own tasks
    client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "Alice's task", "description": "A" }))
        .send()
        .await
        .unwrap();
    client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth2())
        .json(&json!({ "title": "Bob's task", "description": "B" }))
        .send()
        .await
        .unwrap();

    let res = client
        .get(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let tasks: Vec<Value> = res.json().await.unwrap();
    assert_eq!(tasks.len(), 2);
    // The first task was created in the previous test, so Alice has 2 tasks
    // Alice's tasks: "My Task" and "Alice's task"
    assert!(tasks.iter().any(|t| t["title"] == "Alice's task"));

    // GET /tasks/:id - cannot see another user's task
    let create_res = client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "Secret", "description": "Only Alice" }))
        .send()
        .await
        .unwrap();
    let secret_id = create_res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = client
        .get(format!("{}/tasks/{}", base, secret_id))
        .header("Authorization", auth1())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    let res = client
        .get(format!("{}/tasks/{}", base, secret_id))
        .header("Authorization", auth2())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    // PATCH /tasks/:id/status - updates task status
    let create_res = client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "Update Me", "description": "Desc" }))
        .send()
        .await
        .unwrap();
    let update_id = create_res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = client
        .patch(format!("{}/tasks/{}/status", base, update_id))
        .header("Authorization", auth1())
        .json(&json!({ "status": "IN_PROGRESS" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(res.json::<Value>().await.unwrap()["status"], "IN_PROGRESS");

    // PATCH /tasks/:id/status - cannot update another user's task
    let res = client
        .patch(format!("{}/tasks/{}/status", base, update_id))
        .header("Authorization", auth2())
        .json(&json!({ "status": "DONE" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    // PATCH /tasks/:id/status - rejects invalid status
    let res = client
        .patch(format!("{}/tasks/{}/status", base, update_id))
        .header("Authorization", auth1())
        .json(&json!({ "status": "INVALID" }))
        .send()
        .await
        .unwrap();
    assert!(res.status() == 400 || res.status() == 422);

    // DELETE /tasks/:id - deletes own task
    let create_res = client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "Delete Me", "description": "Gone" }))
        .send()
        .await
        .unwrap();
    let delete_id = create_res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = client
        .delete(format!("{}/tasks/{}", base, delete_id))
        .header("Authorization", auth1())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);

    let res = client
        .get(format!("{}/tasks/{}", base, delete_id))
        .header("Authorization", auth1())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    // DELETE /tasks/:id - cannot delete another user's task
    let create_res = client
        .post(format!("{}/tasks", base))
        .header("Authorization", auth1())
        .json(&json!({ "title": "Not Yours", "description": "Mine" }))
        .send()
        .await
        .unwrap();
    let not_yours_id = create_res.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = client
        .delete(format!("{}/tasks/{}", base, not_yours_id))
        .header("Authorization", auth2())
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    clean_db(&pool).await;
}

// ─── Invalid Routes ─────────────────────────────────────────────────────────

#[tokio::test]
async fn invalid_routes_e2e() {
    let (base, pool) = setup().await;
    clean_db(&pool).await;
    let client = Client::new();

    let res = client
        .get(format!("{}/invalid", base))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    let res = client
        .post(format!("{}/invalid", base))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);

    clean_db(&pool).await;
}
