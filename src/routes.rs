use actix_web::web;
use crate::handlers;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1/fruits")
            .route("", web::post().to(handlers::create_fruit))
            .route("", web::get().to(handlers::get_fruits))
            .route("/{id}", web::get().to(handlers::get_fruit_by_id))
            .route("/{id}", web::put().to(handlers::update_fruit))
            .route("/{id}", web::delete().to(handlers::delete_fruit)),
    );
}
