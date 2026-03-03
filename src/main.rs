use actix_web::{get, post, web, App, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Serialize, Deserialize, Clone)]
struct User {
    id: u32,
    name: String,
}

#[derive(Clone)]
struct AppState {
    users: Arc<RwLock<Vec<User>>>,
}

#[get("/users")]
async fn get_users(data: web::Data<AppState>) -> impl Responder {
    let users = data.users.read().await;
    web::Json(users.clone())
}

#[post("/users")]
async fn create_user(user: web::Json<User>, data: web::Data<AppState>) -> impl Responder {
    let mut users = data.users.write().await;
    users.push(user.into_inner());
    "User created"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state = AppState {
        users: Arc::new(RwLock::new(Vec::new())),
    };

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .service(get_users)
            .service(create_user)
    })
    .workers(4) // sesuaikan jumlah core CPU
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
