use actix_web::{self, HttpResponse, Responder, get, web};

#[get("/hello")]
async fn hello() -> HttpResponse {
    HttpResponse::Ok().json("Hello World")
}
