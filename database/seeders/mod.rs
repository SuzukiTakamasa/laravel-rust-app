use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Task, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    create!(Task::factory() { title: "牛乳を買う" }).await?;
    create!(Task::factory().completed() { title: "Laravel Rust を試す" }).await?;

    Ok(())
}
