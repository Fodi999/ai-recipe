/**
 * Shuttle Main Entry Point + API Routes
 * Pure Rules-Based Kitchen Decision Engine
 * NO LLM - Fast, Free, Reliable!
 */

use shuttle_axum::axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde_json::json;
use std::sync::Arc;

mod types;
mod engine;

use crate::engine::DecisionEngine;
use crate::types::*;

#[derive(Clone)]
struct AppState {
    engine: Arc<DecisionEngine>,
}

#[shuttle_runtime::main]
async fn main() -> shuttle_axum::ShuttleAxum {
    // Initialize decision engine (rules-based, no LLM)
    let engine = Arc::new(DecisionEngine::new());
    let state = AppState { engine };
    
    let router = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/decide", post(decide))
        .route("/examples", get(run_examples))
        .with_state(state);
    
    Ok(router.into())
}

/// Root endpoint
async fn root() -> impl IntoResponse {
    Json(json!({
        "name": "AI Kitchen Assistant - Rules Engine",
        "version": "1.0.0",
        "description": "Pure rules-based decision engine. Fast, free, reliable!",
        "endpoints": {
            "POST /decide": "Make a decision based on kitchen state",
            "GET /examples": "Run example scenarios",
            "GET /health": "Health check"
        },
        "architecture": {
            "approach": "90% rules + 10% templates",
            "llm_usage": "None - not needed for decisions!",
            "speed": "<1ms per decision",
            "cost": "$0.00 per request"
        }
    }))
}

/// Health check
async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "engine": "Rules-Based (Deterministic)",
        "features": ["decision_engine", "pure_rules", "zero_cost"]
    }))
}

/// Main decision endpoint
async fn decide(
    State(state): State<AppState>,
    Json(input): Json<EngineInput>,
) -> Result<Json<EngineResponse>, StatusCode> {
    let response = state.engine.decide(&input);
    Ok(Json(response))
}

/// Run example scenarios
async fn run_examples(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut results = Vec::new();
    
    // Example 1: No recipes for fridge
    let example1 = EngineInput {
        fridge_items: vec![
            FridgeItem {
                id: "1".to_string(),
                name: "tomato".to_string(),
                quantity: 3.0,
                unit: "pcs".to_string(),
                expiry_date: None,
                added_at: "2025-12-25T00:00:00Z".to_string(),
            },
        ],
        recipe_catalog: vec![
            Recipe {
                id: "recipe1".to_string(),
                name: "Pasta Carbonara".to_string(),
                category: "Italian".to_string(),
                required_ingredients: vec!["pasta".to_string(), "eggs".to_string()],
                preparation_time: 30,
                servings: 2,
            },
        ],
        recipe_matches: vec![],
        weekly_budget: BudgetInfo {
            weekly_limit: 100.0,
            spent: 20.0,
            currency: "USD".to_string(),
        },
    };
    
    results.push(json!({
        "scenario": "No recipes for fridge items",
        "result": state.engine.decide(&example1)
    }));
    
    // Example 2: Recipe ready to cook
    let example2 = EngineInput {
        fridge_items: vec![
            FridgeItem {
                id: "1".to_string(),
                name: "pasta".to_string(),
                quantity: 500.0,
                unit: "g".to_string(),
                expiry_date: None,
                added_at: "2025-12-25T00:00:00Z".to_string(),
            },
            FridgeItem {
                id: "2".to_string(),
                name: "eggs".to_string(),
                quantity: 6.0,
                unit: "pcs".to_string(),
                expiry_date: None,
                added_at: "2025-12-25T00:00:00Z".to_string(),
            },
        ],
        recipe_catalog: vec![
            Recipe {
                id: "recipe1".to_string(),
                name: "Pasta Carbonara".to_string(),
                category: "Italian".to_string(),
                required_ingredients: vec!["pasta".to_string(), "eggs".to_string()],
                preparation_time: 30,
                servings: 2,
            },
        ],
        recipe_matches: vec![
            RecipeMatch {
                recipe_id: "recipe1".to_string(),
                available_ingredients: 2,
                missing_ingredients: 0,
                missing_items: vec![],
            },
        ],
        weekly_budget: BudgetInfo {
            weekly_limit: 100.0,
            spent: 30.0,
            currency: "USD".to_string(),
        },
    };
    
    results.push(json!({
        "scenario": "Recipe ready to cook",
        "result": state.engine.decide(&example2)
    }));
    
    // Example 3: Budget warning
    let example3 = EngineInput {
        fridge_items: vec![],
        recipe_catalog: vec![],
        recipe_matches: vec![],
        weekly_budget: BudgetInfo {
            weekly_limit: 100.0,
            spent: 85.0,
            currency: "USD".to_string(),
        },
    };
    
    results.push(json!({
        "scenario": "Budget warning",
        "result": state.engine.decide(&example3)
    }));
    
    Ok(Json(json!({
        "examples": results,
        "total": results.len()
    })))
}
