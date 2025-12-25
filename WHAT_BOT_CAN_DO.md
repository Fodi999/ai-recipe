# 🤖 Что умеет твой AI Kitchen Assistant

## ✅ Твой бот работает на http://127.0.0.1:8000

---

## 🧠 Главная функция: Принятие решений

### POST /decide
**Анализирует состояние кухни и принимает умное решение**

#### Что анализирует:
- 📦 **Fridge items** - что есть в холодильнике
- 📖 **Recipe catalog** - доступные рецепты
- ✅ **Recipe matches** - подходящие рецепты
- 💰 **Weekly budget** - недельный бюджет

#### Какие решения принимает:

### 1. 🔴 INGREDIENTS_EXPIRING_SOON (HIGH)
**Продукты истекают!**
```json
{
  "decision": "IngredientsExpiringSoon",
  "priority": "high",
  "suggested_actions": ["OpenRecipe"],
  "context": {
    "expiringItems": 2,
    "expiringIn": 24  // часов
  }
}
```
**Когда:** Продукты истекают < 48 часов  
**Что делать:** Открыть рецепты с этими продуктами

---

### 2. 🔴 BUDGET_WARNING (HIGH)
**Превышение бюджета!**
```json
{
  "decision": "BudgetWarning",
  "priority": "high",
  "suggested_actions": ["ViewBudget"],
  "context": {
    "budgetSpentPercent": 85
  }
}
```
**Когда:** Потрачено ≥80% недельного бюджета  
**Что делать:** Проверить расходы

---

### 3. 🟢 RECIPE_READY_TO_COOK (HIGH)
**Можно готовить!**
```json
{
  "decision": "RecipeReadyToCook",
  "priority": "high",
  "suggested_actions": ["CookRecipe"],
  "context": {
    "matchedRecipes": 2,
    "recipeId": "carbonara",
    "missingIngredients": 0
  }
}
```
**Когда:** Все ингредиенты для рецепта есть  
**Что делать:** Начать готовить!

---

### 4. 🟡 NO_RECIPES_FOR_FRIDGE (MEDIUM)
**Нет подходящих рецептов**
```json
{
  "decision": "NoRecipesForFridge",
  "priority": "medium",
  "suggested_actions": ["AddIngredients", "OpenCatalog"],
  "context": {
    "fridgeItems": 5,
    "matchedRecipes": 0
  }
}
```
**Когда:** Есть продукты, но нет рецептов  
**Что делать:** Докупить ингредиенты или найти новые рецепты

---

### 5. 🟡 ADD_MORE_INGREDIENTS (MEDIUM)
**Почти готово к готовке**
```json
{
  "decision": "AddMoreIngredients",
  "priority": "medium",
  "suggested_actions": ["AddIngredients"],
  "context": {
    "recipeId": "bolognese",
    "missingIngredients": 2,
    "fridgeItems": 8
  }
}
```
**Когда:** Рецепт почти готов, не хватает 1-2 продуктов  
**Что делать:** Докупить недостающее

---

### 6. 🟢 BUDGET_OK (LOW)
**Бюджет в норме**
```json
{
  "decision": "BudgetOk",
  "priority": "low",
  "suggested_actions": ["Ignore"],
  "context": {
    "budgetSpentPercent": 45
  }
}
```
**Когда:** Потрачено <80% бюджета  
**Что делать:** Всё хорошо

---

### 7. ⚪ USER_IDLE (LOW)
**Нет действий**
```json
{
  "decision": "UserIdle",
  "priority": "low",
  "suggested_actions": ["Ignore"],
  "context": {
    "fridgeItems": 0,
    "totalRecipes": 10
  }
}
```
**Когда:** Пустой холодильник или нет данных  
**Что делать:** Ничего

---

## 📊 Endpoints

### GET /
Информация о боте
```bash
curl http://127.0.0.1:8000/
```

### GET /health
Health check
```bash
curl http://127.0.0.1:8000/health
```

### GET /examples
Тестовые сценарии
```bash
curl http://127.0.0.1:8000/examples
```

### POST /decide
Главная функция - принятие решения
```bash
curl -X POST http://127.0.0.1:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [...],
    "recipe_catalog": [...],
    "recipe_matches": [...],
    "weekly_budget": {...}
  }'
```

---

## 🎯 Примеры использования

### Пример 1: Пустой холодильник
```bash
curl -X POST http://127.0.0.1:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [],
    "recipe_catalog": [],
    "recipe_matches": [],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 0.0,
      "currency": "USD"
    }
  }' | jq
```

**Результат:**
```json
{
  "success": true,
  "decision": "UserIdle",
  "priority": "low",
  "suggested_actions": ["Ignore"]
}
```

---

### Пример 2: Готов к готовке
```bash
curl -X POST http://127.0.0.1:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [
      {"id": "1", "name": "pasta", "quantity": 500, "unit": "g", "added_at": "2025-12-25T00:00:00Z"}
    ],
    "recipe_catalog": [
      {"id": "r1", "name": "Pasta", "category": "Italian", "required_ingredients": ["pasta"], "preparation_time": 20, "servings": 2}
    ],
    "recipe_matches": [
      {"recipe_id": "r1", "available_ingredients": 1, "missing_ingredients": 0, "missing_items": []}
    ],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 30.0,
      "currency": "USD"
    }
  }' | jq
```

**Результат:**
```json
{
  "success": true,
  "decision": "RecipeReadyToCook",
  "priority": "high",
  "suggested_actions": ["CookRecipe"],
  "context": {
    "fridgeItems": 1,
    "matchedRecipes": 1,
    "recipeId": "r1"
  }
}
```

---

## 🚀 Характеристики

| Характеристика | Значение |
|----------------|----------|
| **Скорость** | <1ms |
| **Стоимость** | $0.00 |
| **Надёжность** | 100% (детерминистично) |
| **Offline** | ✅ Работает |
| **LLM** | ❌ Не нужен |
| **Масштабируемость** | ∞ (stateless) |

---

## 💡 Как это работает

```
Request → Parse JSON → Apply Rules → Return Decision
   ↓
<1ms, детерминистично, бесплатно
```

### Приоритеты (сверху вниз):
1. **Продукты истекают** (критично!)
2. **Бюджет превышен** (важно!)
3. **Готов готовить** (действуй!)
4. **Нет рецептов** (докупи)
5. **Почти готово** (докупи немного)
6. **Всё ОК** (расслабься)
7. **Idle** (нет данных)

---

## 🧪 Тестирование

```bash
# Все примеры
curl -s http://127.0.0.1:8000/examples | jq

# Первый пример
curl -s http://127.0.0.1:8000/examples | jq '.examples[0]'

# Health
curl -s http://127.0.0.1:8000/health | jq

# Custom запрос
curl -X POST http://127.0.0.1:8000/decide \
  -H "Content-Type: application/json" \
  -d @your-data.json | jq
```

---

## 🎓 Что НЕ умеет (и не должен!)

❌ **Генерировать текст** - это задача frontend  
❌ **Выбирать язык** - frontend решает (PL/EN/RU)  
❌ **Придумывать рецепты** - только анализирует данные  
❌ **Hallucinate** - только правда, только факты  

---

## 🏆 В чём сила

✅ **Детерминистичность** - одинаковый вход = одинаковый выход  
✅ **Скорость** - мгновенные решения  
✅ **Надёжность** - нет случайности  
✅ **Тестируемость** - легко проверить  
✅ **Масштабируемость** - stateless, можно клонировать  
✅ **Бесплатность** - не нужны API ключи  

---

## 📱 Интеграция с Frontend

### React пример:
```typescript
const response = await fetch('http://your-api.com/decide', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    fridge_items: fridgeState,
    recipe_catalog: recipes,
    recipe_matches: matches,
    weekly_budget: budget
  })
});

const decision = await response.json();

// Показываем UI на основе decision.decision
switch(decision.decision) {
  case 'RecipeReadyToCook':
    showNotification('🎉 Можно готовить!');
    break;
  case 'BudgetWarning':
    showAlert('💰 Бюджет на исходе!');
    break;
  // ... etc
}
```

---

## 🚀 Deploy в production

```bash
# Shuttle (easiest)
cargo shuttle deploy

# Docker
docker build -t ai-recipe .
docker run -p 8000:8000 ai-recipe

# Или любой Rust hosting
```

---

## 📊 Метрики (если хочешь отслеживать)

```rust
// В engine.rs можно добавить:
pub struct Metrics {
    decisions_made: u64,
    avg_response_time: f64,
    decision_breakdown: HashMap<DecisionCode, u64>,
}
```

---

## 🎯 Итог

**Твой бот умеет:**
- ✅ Анализировать состояние кухни
- ✅ Принимать 7 типов решений
- ✅ Работать мгновенно (<1ms)
- ✅ Работать бесплатно ($0.00)
- ✅ Работать надёжно (100%)

**Твой бот НЕ умеет (и не должен):**
- ❌ Генерировать тексты (это frontend)
- ❌ Использовать LLM (не нужен!)
- ❌ Hallucinate (только правда)

---

**Это и есть настоящий AI! 🏆**

Правильный, быстрый, надёжный, бесплатный.
