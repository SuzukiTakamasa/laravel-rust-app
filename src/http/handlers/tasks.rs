pub mod completion;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::tasks;
use crate::models::Task;

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct TaskInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = Task::query()
        .order_by(Task::completed.asc())
        .order_by(Task::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Tasks/Index", props! { tasks }))
}

pub async fn store(Valid(input): Valid<TaskInput>) -> laravel::Result<Redirect> {
    create!(Task { ..input }).await?;

    inertia::flash("toast", "タスクを追加しました")?;

    Ok(redirect!(tasks::index))
}

pub async fn edit(task: Task) -> Page {
    inertia::render("Tasks/Edit", props! { task })
}

pub async fn update(mut task: Task, Valid(input): Valid<TaskInput>) -> laravel::Result<Redirect> {
    update!(task { ..input }).await?;

    inertia::flash("toast", "タスクを更新しました")?;

    Ok(redirect!(tasks::index))
}

pub async fn destroy(task: Task) -> laravel::Result<Redirect> {
    task.delete().await?;

    inertia::flash("toast", "タスクを削除しました")?;

    Ok(redirect!(tasks::index))
}
