use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use askama::Template; // Templateトレイトをスコープに取り込む
use crate::templates::HelloTemplate;

mod templates; // Askamaテンプレートを定義したモジュールを宣言

async fn greet() -> impl Responder {
    let template = HelloTemplate {
        name: "Rustacean",
        items: vec!["🦀", "💻", "🚀"],
    };
    HttpResponse::Ok().body(template.render().unwrap())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new().route("/", web::get().to(greet))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}