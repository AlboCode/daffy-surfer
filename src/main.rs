use actix_web::{post, web, App, HttpResponse, HttpServer, Responder, Result};
use actix_web::middleware::Logger;
use serde::{Deserialize, Serialize};
use utoipa::OpenApi;
use utoipa_actix_web::{scope, AppExt};
use utoipa_swagger_ui::SwaggerUi;



#[derive(utoipa::ToSchema)]
#[derive(Deserialize)]
struct WebScrapeBody {
    url: String,
    selector: Option<String>,
    #[serde(default = "bool::default")]
    ai_agent_parsing: bool
}

#[derive(utoipa::ToSchema)]
#[derive(Serialize)]
struct WebScrapeResponse {
    text: String,
    markdown: String
}

#[utoipa::path(responses((status = OK, body = WebScrapeResponse)))]
#[post("/web_scrape")]
async fn web_scrape(body: web::Json<WebScrapeBody>) -> Result<impl Responder> {

    let obj = WebScrapeResponse {
        text: format!("Work in progress... here you will receive the text of {}", &body.url).to_string(),
        markdown: format!("Work in progress... here you will receive the markdown of {}", &body.url).to_string(),
    };

    Ok(web::Json(obj))
}


async fn health() -> impl Responder {
    HttpResponse::Ok().body("Healthy")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {


    #[derive(OpenApi)]
    #[openapi(
        info(description = "🦆 DaffySurf API Doc"),
    )]
    struct ApiDoc;


    HttpServer::new(|| {
            let (app, api) = App::new()
                .into_utoipa_app()
                .openapi(ApiDoc::openapi())
                .service(
                    scope::scope("/api")
                        .service(web_scrape)
                )
                .route("/health", web::get().to(health))
                .map(|app| app.wrap(Logger::default()))

                .split_for_parts();

            app.service(SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", api))
        })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await

}
