# 🧠 AI Kitchen Assistant - Pure Rust Edition

**Rules-based decision engine. Fast, free, reliable. No LLM needed!**

## 🎯 Правильная архитектура

```
┌─────────────────────────────────────────────────────────┐
│  Что видит пользователь: "Умный ИИ помощник!"          │
└───────────────────────┬─────────────────────────────────┘
                        │
         ┌──────────────┴──────────────┐
         │                             │
         ▼                             ▼
┌─────────────────┐           ┌────────────────┐
│  BACKEND (90%)  │           │ FRONTEND (10%) │
│  Rules Engine   │──────────▶│  Templates     │
│  Rust + Shuttle │   JSON    │  i18n + UI     │
│  <1ms           │           │  PL/EN/RU      │
│  $0.00          │           │                │
└─────────────────┘           └────────────────┘
```

**Твоя архитектура = как делают профи! 🏆**

---

## ⚡ Core Principles

- **NO LLM** - Rules are enough!
- **Deterministic** - Same input → same output
- **Fast** - <1ms per decision  
- **Free** - $0.00 per request
- **Reliable** - 100% predictable

---

## ⚡ Core Principles

- **NOT a chatbot** - Returns only structured JSON responses
- **Deterministic** - Same input → same output (no randomness)
- **No natural language output** - Frontend handles all UI text and translations
- **Data-driven** - Analyzes provided data without hallucinations or assumptions

## 🎯 Purpose

This engine helps users:
- Manage fridge ingredients efficiently
- Discover matching recipes from catalog
- Avoid food waste (expiry tracking)
- Stay within weekly budget
- Make conscious cooking decisions

## 📋 Decision Codes

All possible decision outputs:

| Code | Meaning | Priority |
|------|---------|----------|
| `NO_RECIPES_FOR_FRIDGE` | Have ingredients but no matching recipes | medium |
| `RECIPES_AVAILABLE` | Recipes exist in catalog | low |
| `ADD_MORE_INGREDIENTS` | Close to matching a recipe | medium |
| `INGREDIENTS_EXPIRING_SOON` | Items expire within 48 hours | **high** |
| `RECIPE_READY_TO_COOK` | All ingredients available for recipe | **high** |
| `BUDGET_WARNING` | Spent ≥80% of weekly budget | **high** |
| `BUDGET_OK` | Budget under control | low |
| `USER_IDLE` | Default state (no specific action needed) | low |

## 🔧 Action Codes

Suggested actions returned by the engine:

- `OPEN_FRIDGE` - View fridge contents
- `OPEN_CATALOG` - Browse recipe catalog
- `OPEN_RECIPE` - View specific recipe details
- `ADD_INGREDIENTS` - Add missing ingredients
- `COOK_RECIPE` - Start cooking
- `VIEW_BUDGET` - Check budget status
- `IGNORE` - No action required

## 📦 Installation

```bash
npm install
npm run build
```

## 🚀 Usage

```typescript
import { createDecisionEngine } from './engine';
import { EngineInput } from './types';

const engine = createDecisionEngine();

const input: EngineInput = {
  fridgeItems: [...],
  recipeCatalog: [...],
  recipeMatches: [...],
  preparedDishes: [...],
  historyEvents: [...],
  weeklyBudget: { weeklyLimit: 100, spent: 50, currency: "USD" }
};

const response = engine.decide(input);
console.log(response);
```

## 📤 Output Format (STRICT)

Every response follows this structure:

```json
{
  "success": true,
  "decision": "RECIPE_READY_TO_COOK",
  "context": {
    "fridgeItems": 5,
    "matchedRecipes": 2,
    "recipeId": "recipe123"
  },
  "suggestedActions": ["COOK_RECIPE"],
  "priority": "high"
}
```

## 🧪 Run Examples

```bash
npm run example
```

This runs 5 test scenarios demonstrating different decision paths.

## 🔒 Core Logic Rules

### Rule 1: No Recipes for Fridge
```
IF fridgeItems > 0 AND matchedRecipes == 0
→ decision = NO_RECIPES_FOR_FRIDGE
→ actions = [ADD_INGREDIENTS, OPEN_CATALOG]
→ priority = medium
```

### Rule 2: Recipe Ready to Cook
```
IF matchedRecipes > 0 AND missingIngredients == 0
→ decision = RECIPE_READY_TO_COOK
→ actions = [COOK_RECIPE]
→ priority = high
```

### Rule 3: Ingredients Expiring Soon
```
IF any fridge item expires < 48h
→ decision = INGREDIENTS_EXPIRING_SOON
→ actions = [OPEN_RECIPE]
→ priority = high
```

### Rule 4: Budget Warning
```
IF weeklyBudgetSpent >= 80%
→ decision = BUDGET_WARNING
→ actions = [VIEW_BUDGET]
→ priority = high
```

## 📁 Project Structure

```
src/
  ├── types.ts       # TypeScript type definitions
  ├── engine.ts      # Core decision logic
  ├── examples.ts    # Usage examples and tests
  └── index.ts       # Main export file
```

## ⚙️ Configuration

No configuration needed. The engine is purely deterministic and stateless.

## 🚫 What This Engine Does NOT Do

- ❌ Generate natural language messages
- ❌ Choose UI language (Polish/English/etc.)
- ❌ Hallucinate recipes or ingredients
- ❌ Make random decisions
- ❌ Communicate directly with users

## ✅ What Frontend Must Do

- Display localized messages based on decision codes
- Translate action codes into UI buttons
- Handle user interactions
- Manage application state
- Call the engine with fresh data

## 🔄 Determinism Guarantee

```typescript
const resultA = engine.decide(input);
const resultB = engine.decide(input);
// resultA === resultB (always true)
```

## 📝 License

MIT
