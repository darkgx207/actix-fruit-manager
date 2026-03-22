use actix_web::{web, HttpResponse};
use sqlx::SqlitePool;
use crate::{
    errors::AppError,
    models::{CreateFruitDto, UpdateFruitDto},
    services,
};

pub async fn create_fruit(
    pool: web::Data<SqlitePool>,
    payload: web::Json<CreateFruitDto>,
) -> Result<HttpResponse, AppError> {
    let fruit = services::create_fruit(&pool, payload.into_inner()).await?;
    Ok(HttpResponse::Created().json(fruit))
}

pub async fn get_fruits(pool: web::Data<SqlitePool>) -> Result<HttpResponse, AppError> {
    let fruits = services::get_all_fruits(&pool).await?;
    Ok(HttpResponse::Ok().json(fruits))
}

pub async fn get_fruit_by_id(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let fruit = services::get_fruit_by_id(&pool, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(fruit))
}

pub async fn update_fruit(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
    payload: web::Json<UpdateFruitDto>,
) -> Result<HttpResponse, AppError> {
    let fruit = services::update_fruit(&pool, id.into_inner(), payload.into_inner()).await?;
    Ok(HttpResponse::Ok().json(fruit))
}

pub async fn delete_fruit(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    services::delete_fruit(&pool, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}
