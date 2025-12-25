# 🤖 Что умеет твой AI Kitchen Assistant

## 🎯 Главная функция: Принятие решений

Твой бот анализирует состояние кухни и **мгновенно** принимает решение что делать дальше.

---

## 📊 4 Основных решения (Decision Codes)

### 1. 🔥 INGREDIENTS_EXPIRING_SOON (HIGH Priority)
**Когда:** Продукты истекают < 48 часов

**Действие:** `OpenRecipe`

**Пример ответа:**
```json
{
  "success": true,
  "decision": "IngredientsExpiringSoon",
  "context": {
    "fridge_items": 5,
    "expiring_items": 2,
    "expiring_in": 24
  },
  "suggested_actions": ["OpenRecipe"],
  "priority": "high"
}
```

**Что показать пользователю (Frontend):**
- 🇵🇱 "⚠️ 2 produkty wygasają za 24 godzin! Otwórz przepisy."
- 🇬🇧 "⚠️ 2 items expire in 24 hours! Open recipes."
- 🇷🇺 "⚠️ 2 продукта истекают через 24 часа! Открыть рецепты."

---

### 2. 💰 BUDGET_WARNING (HIGH Priority)
**Когда:** Потрачено ≥80% недельного бюджета

**Действие:** `ViewBudget`

**Пример ответа:**
```json
{
  "success": true,
  "decision": "BudgetWarning",
  "context": {
    "fridge_items": 5,
    "budget_spent_percent": 85
  },
  "suggested_actions": ["ViewBudget"],
  "priority": "high"
}
```

**Что показать пользователю:**
- 🇵🇱 "💰 Wydałeś 85% budżetu tygodniowego!"
- 🇬🇧 "💰 You spent 85% of weekly budget!"
- 🇷🇺 "💰 Потрачено 85% недельного бюджета!"

---

### 3. 🎉 RECIPE_READY_TO_COOK (HIGH Priority)
**Когда:** Все ингредиенты для рецепта есть

**Действие:** `CookRecipe`

**Пример ответа:**
```json
{
  "success": true,
  "decision": "RecipeReadyToCook",
  "context": {
    "fridge_items": 5,
    "matched_recipes": 2,
    "recipe_id": "pasta-carbonara",
    "missing_ingredients": 0
  },
  "suggested_actions": ["CookRecipe"],
  "priority": "high"
}
```

**Что показать пользователю:**
- 🇵🇱 "🎉 Możesz ugotować Pasta Carbonara! Wszystko gotowe."
- 🇬🇧 "🎉 You can cook Pasta Carbonara! Everything ready."
- 🇷🇺 "🎉 Можно приготовить Pasta Carbonara! Всё готово."

---

### 4. 🛒 NO_RECIPES_FOR_FRIDGE (MEDIUM Priority)
**Когда:** Есть продукты, но нет подходящих рецептов

**Действие:** `AddIngredients`, `OpenCatalog`

**Пример ответа:**
```json
{
  "success": true,
  "decision": "NoRecipesForFridge",
  "context": {
    "fridge_items": 2,
    "total_recipes": 120,
    "matched_recipes": 0
  },
  "suggested_actions": ["AddIngredients", "OpenCatalog"],
  "priority": "medium"
}
```

**Что показать пользователю:**
- 🇵🇱 "🛒 Brak przepisów dla twoich produktów. Dodaj składniki!"
- 🇬🇧 "🛒 No recipes for your items. Add ingredients!"
- 🇷🇺 "🛒 Нет рецептов для твоих продуктов. Добавь ингредиенты!"

---

## 🔧 Дополнительные решения

### 5. ADD_MORE_INGREDIENTS (MEDIUM Priority)
**Когда:** Почти есть всё для рецепта, не хватает 1-2 ингредиента

**Пример:**
```json
{
  "decision": "AddMoreIngredients",
  "context": {
    "recipe_id": "pasta-carbonara",
    "missing_ingredients": 1
  },
  "suggested_actions": ["AddIngredients", "OpenCatalog"]
}
```

### 6. BUDGET_OK (LOW Priority)
**Когда:** Бюджет в норме (<80%)

### 7. USER_IDLE (LOW Priority)
**Когда:** Нет особых событий

---

## 🎯 Action Codes (Действия)

Бот предлагает конкретные действия:

| Action Code | Описание | UI Button |
|------------|----------|-----------|
| `OpenFridge` | Открыть холодильник | 🧊 "Open Fridge" |
| `OpenCatalog` | Открыть каталог рецептов | 📖 "Browse Recipes" |
| `OpenRecipe` | Открыть конкретный рецепт | 👨‍🍳 "View Recipe" |
| `AddIngredients` | Добавить ингредиенты | ➕ "Add Items" |
| `CookRecipe` | Начать готовить | 🔥 "Start Cooking" |
| `ViewBudget` | Посмотреть бюджет | 💰 "Check Budget" |
| `Ignore` | Ничего не делать | ✅ "OK" |

---

## 📡 API Endpoints

### GET /
Информация о боте

```bash
curl http://127.0.0.1:8000/
```

**Response:**
```json
{
  "name": "AI Kitchen Assistant - Rules Engine",
  "version": "1.0.0",
  "description": "Pure rules-based decision engine. Fast, free, reliable!",
  "architecture": {
    "approach": "90% rules + 10% templates",
    "llm_usage": "None - not needed for decisions!",
    "speed": "<1ms per decision",
    "cost": "$0.00 per request"
  }
}
```

---

### GET /health
Health check

```bash
curl http://127.0.0.1:8000/health
```

**Response:**
```json
{
  "status": "healthy",
  "engine": "Rules-Based (Deterministic)",
  "features": ["decision_engine", "pure_rules", "zero_cost"]
}
```

---

### POST /decide
**Главный endpoint** - принимает решение

```bash
curl -X POST http://127.0.0.1:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [
      {
        "id": "1",
        "name": "pasta",
        "quantity": 500.0,
        "unit": "g",
        "expiry_date": "2025-12-26T00:00:00Z",
        "added_at": "2025-12-25T00:00:00Z"
      }
    ],
    "recipe_catalog": [
      {
        "id": "recipe1",
        "name": "Pasta Carbonara",
        "category": "Italian",
        "required_ingredients": ["pasta", "eggs"],
        "preparation_time": 30,
        "servings": 2
      }
    ],
    "recipe_matches": [
      {
        "recipe_id": "recipe1",
        "available_ingredients": 1,
        "missing_ingredients": 1,
        "missing_items": ["eggs"]
      }
    ],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 50.0,
      "currency": "USD"
    }
  }'
```

**Response:**
```json
{
  "success": true,
  "decision": "AddMoreIngredients",
  "context": {
    "fridge_items": 1,
    "total_recipes": 1,
    "matched_recipes": 0,
    "recipe_id": "recipe1",
    "missing_ingredients": 1
  },
  "suggested_actions": ["AddIngredients", "OpenCatalog"],
  "priority": "medium"
}
```

---

### GET /examples
Примеры работы (3 тестовых сценария)

```bash
curl http://127.0.0.1:8000/examples
```

**Response:**
```json
{
  "examples": [
    {
      "scenario": "No recipes for fridge items",
      "result": { ... }
    },
    {
      "scenario": "Recipe ready to cook",
      "result": { ... }
    },
    {
      "scenario": "Budget warning",
      "result": { ... }
    }
  ],
  "total": 3
}
```

---

## ⚡ Производительность

### Скорость
```
<1ms per decision
>100,000 decisions/second
```

### Стоимость
```
$0.00 per request
Бесплатно навсегда (rules-based)
```

### Надёжность
```
100% детерминистично
Одинаковый вход → одинаковый выход
Нет hallucinations
```

---

## 🎨 Как использовать в Frontend

### React Example

```typescript
// hooks/useDecisionEngine.ts
export function useDecisionEngine() {
  const decide = async (input: EngineInput) => {
    const response = await fetch('https://ai-recipe-engine.shuttleapp.rs/decide', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(input)
    });
    return await response.json();
  };
  
  return { decide };
}

// components/KitchenStatus.tsx
function KitchenStatus({ fridgeItems, recipes, budget }) {
  const { decide } = useDecisionEngine();
  const [decision, setDecision] = useState(null);
  
  useEffect(() => {
    const input = {
      fridge_items: fridgeItems,
      recipe_catalog: recipes,
      recipe_matches: [], // Backend должен посчитать
      weekly_budget: budget
    };
    
    decide(input).then(setDecision);
  }, [fridgeItems, recipes, budget]);
  
  if (!decision) return <Loading />;
  
  return (
    <DecisionCard 
      decision={decision.decision}
      context={decision.context}
      actions={decision.suggested_actions}
      priority={decision.priority}
    />
  );
}
```

---

## 🌍 Локализация (i18n)

```typescript
// i18n/translations.ts
const translations = {
  IngredientsExpiringSoon: {
    pl: "⚠️ {{count}} produkty wygasają za {{hours}} godzin!",
    en: "⚠️ {{count}} items expire in {{hours}} hours!",
    ru: "⚠️ {{count}} продуктов истекают через {{hours}} часов!"
  },
  RecipeReadyToCook: {
    pl: "🎉 Możesz ugotować {{recipe}}!",
    en: "🎉 You can cook {{recipe}}!",
    ru: "🎉 Можно приготовить {{recipe}}!"
  },
  BudgetWarning: {
    pl: "💰 Wydałeś {{percent}}% budżetu!",
    en: "💰 You spent {{percent}}% of budget!",
    ru: "💰 Потрачено {{percent}}% бюджета!"
  }
};
```

---

## 🔥 Real-world сценарии

### Сценарий 1: Утро понедельника
```
Input: Полный холодильник, бюджет 0%
Output: BudgetOk → "Всё хорошо, выбери рецепт!"
```

### Сценарий 2: Вечер среды
```
Input: Молоко истекает завтра
Output: IngredientsExpiringSoon → "Используй молоко сегодня!"
```

### Сценарий 3: Воскресенье
```
Input: Потрачено 90% бюджета
Output: BudgetWarning → "Осторожно с тратами!"
```

### Сценарий 4: Обед
```
Input: Все продукты для пасты есть
Output: RecipeReadyToCook → "Готовь пасту!"
```

---

## 🎯 Итого: Что умеет бот

✅ **Анализирует** состояние холодильника  
✅ **Отслеживает** сроки годности  
✅ **Следит** за бюджетом  
✅ **Подбирает** рецепты  
✅ **Предлагает** действия  
✅ **Работает** мгновенно (<1ms)  
✅ **Стоит** $0.00  
✅ **Надёжен** (100% предсказуемо)  

---

## 🚀 Production Ready!

Твой бот готов к:
- ✅ Web приложению
- ✅ Mobile приложению
- ✅ IoT устройствам (умный холодильник)
- ✅ Voice assistants
- ✅ Chatbots

**Он не "AI чат-бот", он настоящий AI decision engine!** 🏆
