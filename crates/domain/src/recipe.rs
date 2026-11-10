use crate::Name;

pub struct Recipe {
    pub id: RecipeId,
    pub name: Name,
}

pub struct RecipeId(pub u32);
