use sqlx::SqlitePool;
use crate::{
    errors::AppError,
    models::{CreateFruitDto, Fruit, UpdateFruitDto},
};

pub async fn create_fruit(pool: &SqlitePool, dto: CreateFruitDto) -> Result<Fruit, AppError> {
    let fruit = sqlx::query_as!(
        Fruit,
        r#"
        INSERT INTO fruits (name, description, price)
        VALUES (?1, ?2, ?3)
        RETURNING id, name, description, price
        "#,
        dto.name,
        dto.description,
        dto.price
    )
    .fetch_one(pool)
    .await?;

    Ok(fruit)
}

pub async fn get_all_fruits(pool: &SqlitePool) -> Result<Vec<Fruit>, AppError> {
    let fruits = sqlx::query_as!(Fruit, "SELECT id, name, description, price FROM fruits")
        .fetch_all(pool)
        .await?;

    Ok(fruits)
}

pub async fn get_fruit_by_id(pool: &SqlitePool, id: i64) -> Result<Fruit, AppError> {
    let fruit = sqlx::query_as!(
        Fruit,
        "SELECT id, name, description, price FROM fruits WHERE id = ?1",
        id
    )
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(fruit)
}

pub async fn update_fruit(
    pool: &SqlitePool,
    id: i64,
    dto: UpdateFruitDto,
) -> Result<Fruit, AppError> {
    let current = get_fruit_by_id(pool, id).await?;

    let name = dto.name.unwrap_or(current.name);
    let desc = dto.description.or(current.description);
    let price = dto.price.unwrap_or(current.price);

    let updated_fruit = sqlx::query_as!(
        Fruit,
        r#"
        UPDATE fruits
        SET name = ?1, description = ?2, price = ?3
        WHERE id = ?4
        RETURNING id, name, description, price
        "#,
        name,
        desc,
        price,
        id
    )
    .fetch_one(pool)
    .await?;

    Ok(updated_fruit)
}

pub async fn delete_fruit(pool: &SqlitePool, id: i64) -> Result<(), AppError> {
    let result = sqlx::query!("DELETE FROM fruits WHERE id = ?1", id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(())
}
