use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::tasks;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/tasks");

    resource!(tasks).except([Action::Create, Action::Show]);
    resource!(tasks::completion).single();

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
