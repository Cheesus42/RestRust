use serde::Serialize;
use std::{array, sync::Mutex};

use actix_files::Files;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, web};

#[derive(Debug)]
struct AppState {
    scores: Mutex<Vec<Score>>,
}

impl AppState {
    fn insert_score(&self, score: Score) {
        let mut array = self.scores.lock().expect("could not fetch scoreboard");
        let pos = array
            .binary_search_by(|s| s.score.cmp(&score.score).reverse())
            .unwrap_or_else(|e| e);

        array.insert(pos, score);

        if array.len() > 10 {
            array.truncate(10);
        }
    }
    fn fetch_scores(&self) -> Vec<Score> {
        self.scores.lock().unwrap().clone()
    }
}

#[derive(Serialize, Debug, Clone)]
struct Score {
    id: usize,
    name: String,
    score: usize,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state = web::Data::new(AppState {
        scores: Mutex::new(Vec::new()),
    });
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .service(add_score)
            .service(fetch)
            //.service(minus)
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

#[post("/addscore/{id}/{name}/{score}")]
async fn add_score(
    data: web::Data<AppState>,
    path: web::Path<(usize, String, usize)>,
) -> impl Responder {
    let (id, name, score) = path.into_inner();
    let new_score = Score {
        id: id,
        name: name,
        score: score,
    };
    let array = data;
    array.insert_score(new_score);
    HttpResponse::Ok()
}

#[get("/fetchscores")]
async fn fetch(data: web::Data<AppState>) -> impl Responder {
    let res = data.fetch_scores();
    web::Json(res)
}

/*#[get("/hello/{name}/{number}")]
async fn hello(data: web::Data<AppState>, path: web::Path<(String, usize)>) -> impl Responder {
    println!("OMG I GOT A REQUEST GUYS WE NEED TO UPDATE THE LEADERBOARD");
    let (name, number) = path.into_inner();
    let mut counter = data.request_count.lock().unwrap();
    let entry = counter.entry(name).or_insert(0);
    *entry = number;
    println!("THIS IS OUR LEADERBOARD: {:?}", counter);
    HttpResponse::Ok()
        .content_type("text/plain")
        .body(format!("{:?}", counter))
}*/
/*#[get("/minus/{name}/{number}")]
async fn minus(data: web::Data<AppState>, path: web::PAth<(String, us)) -> impl Responder {
    println!("OH NOW THE NUMBER IS GETTING SMALLER!!!!???");
    let mut counter = data.request_count.lock().unwrap();
    *counter -= 1;
    println!("THERE IS ONLY {} LEFT", counter);
    HttpResponse::Ok().content_type("text/plain").body(format!(
        "OMG THE NUMBER IS GETTING SMALLER THERE IS ONLY {} LEFT!!!!",
        counter
    ))
}*/
