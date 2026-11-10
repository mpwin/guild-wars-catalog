use std::collections::HashMap;

use domain::{
    Name,
    recipe::{Recipe, RecipeId},
};
use serde::Deserialize;

use crate::client::Client;

impl Client {
    pub async fn recipe_ids(&self) -> reqwest::Result<Vec<RecipeId>> {
        let ids: Vec<u32> = self.get("recipes", &()).await?;
        Ok(ids.into_iter().map(RecipeId).collect())
    }

    pub async fn recipes(&self, ids: &[RecipeId]) -> reqwest::Result<Vec<Recipe>> {
        let ids = ids
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let recipes: Vec<ApiRecipe> = self.get("recipes", &[("ids", ids)]).await?;

        let item_ids = recipes
            .iter()
            .map(|recipe| recipe.output_item_id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let items: Vec<ApiItem> = self.get("items", &[("ids", item_ids)]).await?;

        let names: HashMap<u32, String> =
            items.into_iter().map(|item| (item.id, item.name)).collect();

        Ok(recipes
            .into_iter()
            .filter_map(|recipe| import(recipe, &names))
            .collect())
    }
}

fn import(recipe: ApiRecipe, names: &HashMap<u32, String>) -> Option<Recipe> {
    let id = RecipeId(recipe.id);
    let name = Name::new(names.get(&recipe.output_item_id)?).ok()?;

    Some(Recipe { id, name })
}

#[derive(Deserialize)]
struct ApiRecipe {
    id: u32,
    output_item_id: u32,
}

#[derive(Deserialize)]
struct ApiItem {
    id: u32,
    name: String,
}
