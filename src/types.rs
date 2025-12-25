/**
 * AI Kitchen Assistant - Type Definitions
 * Pure rules-based decision engine
 * NO LLM types needed!
 */

use serde::{Deserialize, Serialize};

// ===== DECISION CODES =====
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DecisionCode {
    NoRecipesForFridge,
    RecipesAvailable,
    AddMoreIngredients,
    IngredientsExpiringSoon,
    RecipeReadyToCook,
    BudgetWarning,
    BudgetOk,
    UserIdle,
}

// ===== ACTION CODES =====
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionCode {
    OpenFridge,
    OpenCatalog,
    OpenRecipe,
    AddIngredients,
    CookRecipe,
    ViewBudget,
    Ignore,
}

// ===== PRIORITY LEVELS =====
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

// ===== INPUT DATA STRUCTURES =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FridgeItem {
    pub id: String,
    pub name: String,
    pub quantity: f32,
    pub unit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub category: String,
    pub required_ingredients: Vec<String>,
    pub preparation_time: u32,
    pub servings: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeMatch {
    pub recipe_id: String,
    pub available_ingredients: u32,
    pub missing_ingredients: u32,
    pub missing_items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetInfo {
    pub weekly_limit: f32,
    pub spent: f32,
    pub currency: String,
}

// ===== ENGINE INPUT =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineInput {
    pub fridge_items: Vec<FridgeItem>,
    pub recipe_catalog: Vec<Recipe>,
    pub recipe_matches: Vec<RecipeMatch>,
    pub weekly_budget: BudgetInfo,
}

// ===== ENGINE OUTPUT (STRICT FORMAT) =====
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fridge_items: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_recipes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_recipes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiring_items: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiring_in: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_spent_percent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_ingredients: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineResponse {
    pub success: bool,
    pub decision: DecisionCode,
    pub context: DecisionContext,
    pub suggested_actions: Vec<ActionCode>,
    pub priority: Priority,
}
