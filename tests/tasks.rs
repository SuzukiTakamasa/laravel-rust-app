use app::http::handlers::tasks;
use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_task_list_shows_open_tasks_first(app: Application) -> laravel::Result<()> {
    let done = Task::factory().completed().create().await?;
    let open = Task::factory().create().await?;

    app.get("/tasks")
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.0.id", open.id)
        .equals("tasks.1.id", done.id);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_created(app: Application) {
    app.post("/tasks")
        .form([("title", "牛乳を買う"), ("description", "低脂肪")])
        .await
        .assert_redirect_to(route!(tasks::index).unwrap());

    app.assert_database_has(
        "tasks",
        json!({ "title": "牛乳を買う", "description": "低脂肪", "completed": false }),
    )
    .await;
}

#[laravel::test]
async fn a_task_requires_a_title(app: Application) {
    app.post("/tasks")
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("tasks", 0).await;
}

#[laravel::test]
async fn a_task_can_be_updated(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.put(route!(tasks::update, &task)?)
        .form([("title", "更新後")])
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.title, "更新後");

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_completed_and_reopened(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(route!(tasks::completion::store, &task)?)
        .await
        .assert_redirect();
    assert!(Task::find_or_fail(task.id).await?.completed);

    app.delete(route!(tasks::completion::destroy, &task)?)
        .await
        .assert_redirect();
    assert!(!Task::find_or_fail(task.id).await?.completed);

    Ok(())
}

#[laravel::test]
async fn a_task_can_be_deleted(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.delete(route!(tasks::destroy, &task)?)
        .await
        .assert_redirect();

    app.assert_model_missing(&task).await;

    Ok(())
}
