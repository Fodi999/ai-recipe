# AI Kitchen Assistant - Rust + Shuttle Implementation

Deterministic decision engine written in pure Rust, deployable with Shuttle.

## 🚀 Tech Stack

- **Rust** - Type-safe, fast, deterministic
- **Shuttle** - Easy deployment and hosting
- **Axum** - Web framework (used by Shuttle)
- **Serde** - JSON serialization
- **Tokio** - Async runtime

## 📦 Setup

```bash
# Install Shuttle CLI
cargo install cargo-shuttle

# Initialize project
cargo shuttle init --template axum

# Run locally
cargo shuttle run

# Deploy to production
cargo shuttle deploy
```

## 🏗️ Project Structure

```
src/
  ├── main.rs          # Shuttle entry point + API routes
  ├── types.rs         # All type definitions
  ├── engine.rs        # Core decision logic
  └── examples.rs      # Test scenarios
```

## 🔧 API Endpoints

```
POST /decide         - Main decision endpoint
GET  /health        - Health check
GET  /examples      - Run test scenarios
```

## 📤 Example Request

```bash
curl -X POST http://localhost:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridgeItems": [...],
    "recipeCatalog": [...],
    "recipeMatches": [...],
    "preparedDishes": [],
    "historyEvents": [],
    "weeklyBudget": {
      "weeklyLimit": 100,
      "spent": 50,
      "currency": "USD"
    }
  }'
```

## 📊 Response

```json
{
  "success": true,
  "decision": "RECIPE_READY_TO_COOK",
  "context": {
    "fridgeItems": 5,
    "matchedRecipes": 2
  },
  "suggestedActions": ["COOK_RECIPE"],
  "priority": "high"
}
```

## 🎯 Advantages of Rust + Shuttle

✅ **Type safety** - Compile-time guarantees  
✅ **Performance** - Native speed  
✅ **No runtime errors** - Rust's ownership model  
✅ **Easy deployment** - One command with Shuttle  
✅ **Auto-scaling** - Handled by Shuttle  
✅ **Zero cost abstractions** - No performance overhead  

## 🚀 Deployment

```bash
# Deploy to Shuttle cloud
cargo shuttle deploy

# Get deployment URL
# https://ai-recipe-engine.shuttleapp.rs
```

Your service will be live with HTTPS, monitoring, and logs included!
