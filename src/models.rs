use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password: String,
}

impl User {
    pub async fn find_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as(r#"SELECT id, username, password FROM "user" WHERE username = $1"#)
            .bind(username)
            .fetch_optional(pool)
            .await
    }

    pub async fn create(pool: &PgPool, username: &str, password: &str) -> Result<User, sqlx::Error> {
        sqlx::query_as(
            r#"INSERT INTO "user" (username, password) VALUES ($1, $2) RETURNING id, username, password"#,
        )
        .bind(username)
        .bind(password)
        .fetch_one(pool)
        .await
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: String,
    pub user_id: Uuid,
}

impl Task {
    pub async fn find_by_id_and_user(
        pool: &PgPool,
        task_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<Task>, sqlx::Error> {
        sqlx::query_as(
            r#"SELECT id, title, description, status, user_id FROM task WHERE id = $1 AND user_id = $2"#,
        )
        .bind(task_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn list_for_user(
        pool: &PgPool,
        user_id: Uuid,
        status: Option<&str>,
        search: Option<&str>,
    ) -> Result<Vec<Task>, sqlx::Error> {
        let mut query = r#"SELECT id, title, description, status, user_id FROM task WHERE user_id = $1"#.to_string();
        let mut idx = 2;

        if status.is_some() {
            query.push_str(&format!(" AND status = ${}", idx));
            idx += 1;
        }
        if search.is_some() {
            query.push_str(&format!(
                " AND (LOWER(title) LIKE LOWER(${}) OR LOWER(description) LIKE LOWER(${}))",
                idx,
                idx
            ));
            idx += 1;
        }
        query.push_str(" ORDER BY title");

        let mut q = sqlx::query_as::<_, Task>(&query).bind(user_id);

        if let Some(s) = status {
            q = q.bind(s);
        }
        if let Some(s) = search {
            let pattern = format!("%{}%", s);
            q = q.bind(pattern);
        }

        q.fetch_all(pool).await
    }

    pub async fn create(
        pool: &PgPool,
        title: &str,
        description: &str,
        user_id: Uuid,
    ) -> Result<Task, sqlx::Error> {
        sqlx::query_as(
            r#"INSERT INTO task (title, description, status, user_id) VALUES ($1, $2, 'OPEN', $3) RETURNING id, title, description, status, user_id"#,
        )
        .bind(title)
        .bind(description)
        .bind(user_id)
        .fetch_one(pool)
        .await
    }

    pub async fn update_status(
        pool: &PgPool,
        task_id: Uuid,
        user_id: Uuid,
        new_status: &str,
    ) -> Result<Option<Task>, sqlx::Error> {
        sqlx::query_as(
            r#"UPDATE task SET status = $1 WHERE id = $2 AND user_id = $3 RETURNING id, title, description, status, user_id"#,
        )
        .bind(new_status)
        .bind(task_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, task_id: Uuid, user_id: Uuid) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"DELETE FROM task WHERE id = $1 AND user_id = $2"#,
        )
        .bind(task_id)
        .bind(user_id)
        .execute(pool)
        .await?;
        Ok(result.rows_affected())
    }
}
