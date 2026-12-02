use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::tasks;
use crate::models::Task;

pub async fn store(mut task: Task) -> laravel::Result<Redirect> {
    update!(task { completed: true }).await?;

    Ok(redirect!(tasks::index))
}

pub async fn destroy(mut task: Task) -> laravel::Result<Redirect> {
    update!(task { completed: false }).await?;

    Ok(redirect!(tasks::index))
}
