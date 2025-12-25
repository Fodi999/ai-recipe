/**
 * Decision Engine - Pure Rules-Based Logic
 * NO LLM - Fast, Free, Reliable
 * 
 * 90% работы: детерминистические правила
 * 0% работы: LLM не нужен!
 */

use chrono::{DateTime, Utc, Duration};
use crate::types::*;

pub struct DecisionEngine {
    // Никаких LLM моделей!
    // Только чистая логика
}

impl DecisionEngine {
    pub fn new() -> Self {
        Self {}
    }
    
    /// Main decision function - pure rules
    pub fn decide(&self, input: &EngineInput) -> EngineResponse {
        // Calculate metrics
        let fridge_count = input.fridge_items.len() as u32;
        let total_recipes = input.recipe_catalog.len() as u32;
        let matched_recipes = input.recipe_matches
            .iter()
            .filter(|m| m.missing_ingredients == 0)
            .count() as u32;
        
        let budget_percent = self.calculate_budget_percent(&input.weekly_budget);
        let expiring_items = self.get_expiring_items(&input.fridge_items, 48);
        
        // RULE 3 - Expiring ingredients (HIGHEST PRIORITY)
        if !expiring_items.is_empty() {
            return self.create_response(
                true,
                DecisionCode::IngredientsExpiringSoon,
                DecisionContext {
                    fridge_items: Some(fridge_count),
                    expiring_items: Some(expiring_items.len() as u32),
                    expiring_in: Some(self.get_min_expiry_hours(&expiring_items)),
                    ..Default::default()
                },
                vec![ActionCode::OpenRecipe],
                Priority::High,
            );
        }
        
        // RULE 4 - Budget warning
        if budget_percent >= 80.0 {
            return self.create_response(
                true,
                DecisionCode::BudgetWarning,
                DecisionContext {
                    fridge_items: Some(fridge_count),
                    budget_spent_percent: Some(budget_percent as u32),
                    ..Default::default()
                },
                vec![ActionCode::ViewBudget],
                Priority::High,
            );
        }
        
        // RULE 2 - Ready to cook
        if matched_recipes > 0 {
            let best_match = self.get_best_match(&input.recipe_matches);
            return self.create_response(
                true,
                DecisionCode::RecipeReadyToCook,
                DecisionContext {
                    fridge_items: Some(fridge_count),
                    total_recipes: Some(total_recipes),
                    matched_recipes: Some(matched_recipes),
                    recipe_id: best_match.map(|m| m.recipe_id.clone()),
                    missing_ingredients: Some(0),
                    ..Default::default()
                },
                vec![ActionCode::CookRecipe],
                Priority::High,
            );
        }
        
        // RULE 1 - No recipes for fridge
        if fridge_count > 0 && matched_recipes == 0 {
            return self.create_response(
                true,
                DecisionCode::NoRecipesForFridge,
                DecisionContext {
                    fridge_items: Some(fridge_count),
                    total_recipes: Some(total_recipes),
                    matched_recipes: Some(0),
                    ..Default::default()
                },
                vec![ActionCode::AddIngredients, ActionCode::OpenCatalog],
                Priority::Medium,
            );
        }
        
        // Additional: Add more ingredients
        if !input.recipe_matches.is_empty() {
            let closest = self.get_closest_match(&input.recipe_matches);
            if let Some(match_data) = closest {
                return self.create_response(
                    true,
                    DecisionCode::AddMoreIngredients,
                    DecisionContext {
                        fridge_items: Some(fridge_count),
                        total_recipes: Some(total_recipes),
                        matched_recipes: Some(0),
                        recipe_id: Some(match_data.recipe_id.clone()),
                        missing_ingredients: Some(match_data.missing_ingredients),
                        ..Default::default()
                    },
                    vec![ActionCode::AddIngredients, ActionCode::OpenCatalog],
                    Priority::Medium,
                );
            }
        }
        
        // Budget OK
        if budget_percent > 0.0 && budget_percent < 80.0 {
            return self.create_response(
                true,
                DecisionCode::BudgetOk,
                DecisionContext {
                    fridge_items: Some(fridge_count),
                    budget_spent_percent: Some(budget_percent as u32),
                    ..Default::default()
                },
                vec![ActionCode::Ignore],
                Priority::Low,
            );
        }
        
        // Default: User idle
        self.create_response(
            true,
            DecisionCode::UserIdle,
            DecisionContext {
                fridge_items: Some(fridge_count),
                total_recipes: Some(total_recipes),
                ..Default::default()
            },
            vec![ActionCode::Ignore],
            Priority::Low,
        )
    }
    
    // ============================================
    // ВСПОМОГАТЕЛЬНЫЕ МЕТОДЫ
    // ============================================
    
    fn calculate_budget_percent(&self, budget: &BudgetInfo) -> f32 {
        if budget.weekly_limit == 0.0 {
            return 0.0;
        }
        (budget.spent / budget.weekly_limit) * 100.0
    }
    
    fn get_expiring_items(&self, items: &[FridgeItem], within_hours: i64) -> Vec<FridgeItem> {
        items
            .iter()
            .filter(|item| {
                if let Some(ref expiry_str) = item.expiry_date {
                    if let Ok(expiry) = DateTime::parse_from_rfc3339(expiry_str) {
                        let now = Utc::now();
                        let threshold = now + Duration::hours(within_hours);
                        return expiry <= threshold && expiry > now;
                    }
                }
                false
            })
            .cloned()
            .collect()
    }
    
    fn get_min_expiry_hours(&self, items: &[FridgeItem]) -> u32 {
        items
            .iter()
            .filter_map(|item| {
                item.expiry_date.as_ref().and_then(|expiry_str| {
                    DateTime::parse_from_rfc3339(expiry_str).ok().map(|expiry| {
                        let now = Utc::now();
                        let duration = expiry.signed_duration_since(now);
                        duration.num_hours().max(0) as u32
                    })
                })
            })
            .min()
            .unwrap_or(0)
    }
    
    fn get_best_match<'a>(&self, matches: &'a [RecipeMatch]) -> Option<&'a RecipeMatch> {
        matches
            .iter()
            .filter(|m| m.missing_ingredients == 0)
            .max_by_key(|m| m.available_ingredients)
    }
    
    fn get_closest_match<'a>(&self, matches: &'a [RecipeMatch]) -> Option<&'a RecipeMatch> {
        matches
            .iter()
            .filter(|m| m.missing_ingredients > 0)
            .min_by_key(|m| m.missing_ingredients)
    }
    
    fn create_response(
        &self,
        success: bool,
        decision: DecisionCode,
        context: DecisionContext,
        suggested_actions: Vec<ActionCode>,
        priority: Priority,
    ) -> EngineResponse {
        EngineResponse {
            success,
            decision,
            context,
            suggested_actions,
            priority,
        }
    }
}

// ============================================
// PERFORMANCE METRICS
// ============================================
impl DecisionEngine {
    /// Benchmark: сколько решений в секунду
    pub fn benchmark(&self, iterations: usize) -> f64 {
        use std::time::Instant;
        
        let test_input = EngineInput {
            fridge_items: vec![
                FridgeItem {
                    id: "1".to_string(),
                    name: "test".to_string(),
                    quantity: 1.0,
                    unit: "pcs".to_string(),
                    expiry_date: None,
                    added_at: "2025-12-25T00:00:00Z".to_string(),
                },
            ],
            recipe_catalog: vec![],
            recipe_matches: vec![],
            weekly_budget: BudgetInfo {
                weekly_limit: 100.0,
                spent: 20.0,
                currency: "USD".to_string(),
            },
        };
        
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = self.decide(&test_input);
        }
        let elapsed = start.elapsed();
        
        let decisions_per_sec = iterations as f64 / elapsed.as_secs_f64();
        decisions_per_sec
    }
}

impl Default for DecisionContext {
    fn default() -> Self {
        Self {
            fridge_items: None,
            total_recipes: None,
            matched_recipes: None,
            expiring_items: None,
            expiring_in: None,
            budget_spent_percent: None,
            recipe_id: None,
            missing_ingredients: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_decision_engine() {
        let engine = DecisionEngine::new();
        
        let input = EngineInput {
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
            recipe_catalog: vec![],
            recipe_matches: vec![],
            weekly_budget: BudgetInfo {
                weekly_limit: 100.0,
                spent: 20.0,
                currency: "USD".to_string(),
            },
        };
        
        let response = engine.decide(&input);
        assert_eq!(response.success, true);
        assert_eq!(response.decision, DecisionCode::NoRecipesForFridge);
    }
    
    #[test]
    fn test_performance() {
        let engine = DecisionEngine::new();
        let decisions_per_sec = engine.benchmark(10_000);
        
        println!("Performance: {:.0} decisions/sec", decisions_per_sec);
        
        // Должно быть >100,000 decisions/sec (rules-based очень быстрый!)
        assert!(decisions_per_sec > 100_000.0);
    }
    
    #[test]
    fn test_determinism() {
        let engine = DecisionEngine::new();
        
        let input = EngineInput {
            fridge_items: vec![],
            recipe_catalog: vec![],
            recipe_matches: vec![],
            weekly_budget: BudgetInfo {
                weekly_limit: 100.0,
                spent: 50.0,
                currency: "USD".to_string(),
            },
        };
        
        let response1 = engine.decide(&input);
        let response2 = engine.decide(&input);
        
        // Одинаковый вход = одинаковый выход
        assert_eq!(
            serde_json::to_string(&response1).unwrap(),
            serde_json::to_string(&response2).unwrap()
        );
    }
}
