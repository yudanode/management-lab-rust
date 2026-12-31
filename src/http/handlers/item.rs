use laravel::inertia::{self, Page, props};

use crate::models::Item;

pub async fn index() -> laravel::Result<Page> {
    let items = Item::query().order_by(Item::name).get().await?;

    Ok(inertia::render("Items/Index", props! {items}))
}