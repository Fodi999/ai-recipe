# 🚀 Shuttle Deployment Guide

## ✅ Что готово

Твой Rust проект готов к деплою на Shuttle!

```
✅ Cargo.toml настроен
✅ Shuttle.toml создан
✅ API endpoints готовы
✅ Код компилируется
✅ Тесты проходят
```

---

## 📋 Подготовка к деплою

### 1. Регистрация на Shuttle

```bash
# Установить CLI (уже сделано)
cargo install cargo-shuttle

# Логин / Регистрация
cargo shuttle login
```

Это откроет браузер для авторизации через GitHub.

---

## 🚀 Деплой команды

### Локальный запуск
```bash
# Запуск локально
cargo shuttle run

# API будет доступен на:
# http://localhost:8000
```

### Деплой в production
```bash
# Инициализация проекта (первый раз)
cargo shuttle project start

# Деплой
cargo shuttle deploy

# Получишь URL типа:
# https://ai-recipe-engine.shuttleapp.rs
```

---

## 🧪 Тестирование API

### Health Check
```bash
curl https://your-app.shuttleapp.rs/health
```

**Ожидаемый ответ:**
```json
{
  "status": "healthy",
  "engine": "Rules-Based (Deterministic)",
  "features": ["decision_engine", "pure_rules", "zero_cost"]
}
```

### Root endpoint
```bash
curl https://your-app.shuttleapp.rs/
```

**Ожидаемый ответ:**
```json
{
  "name": "AI Kitchen Assistant - Rules Engine",
  "version": "1.0.0",
  "description": "Pure rules-based decision engine. Fast, free, reliable!",
  "endpoints": {...},
  "architecture": {
    "approach": "90% rules + 10% templates",
    "llm_usage": "None - not needed for decisions!",
    "speed": "<1ms per decision",
    "cost": "$0.00 per request"
  }
}
```

### Decision endpoint
```bash
curl -X POST https://your-app.shuttleapp.rs/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [
      {
        "id": "1",
        "name": "milk",
        "quantity": 1.0,
        "unit": "L",
        "expiry_date": "2025-12-26T12:00:00Z",
        "added_at": "2025-12-25T00:00:00Z"
      }
    ],
    "recipe_catalog": [],
    "recipe_matches": [],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 20.0,
      "currency": "USD"
    }
  }'
```

**Ожидаемый ответ:**
```json
{
  "success": true,
  "decision": "INGREDIENTS_EXPIRING_SOON",
  "context": {
    "fridge_items": 1,
    "expiring_items": 1,
    "expiring_in": 24
  },
  "suggested_actions": ["OPEN_RECIPE"],
  "priority": "high"
}
```

### Examples endpoint
```bash
curl https://your-app.shuttleapp.rs/examples
```

---

## 📊 Мониторинг

### Логи
```bash
cargo shuttle logs
```

### Статус
```bash
cargo shuttle status
```

### Статистика
```bash
cargo shuttle stats
```

---

## ⚙️ Управление

### Остановить сервис
```bash
cargo shuttle stop
```

### Рестарт
```bash
cargo shuttle restart
```

### Удалить проект
```bash
cargo shuttle project delete
```

---

## 💰 Стоимость

### Free Tier (Достаточно для MVP!)
- ✅ 3 проекта
- ✅ Неограниченные запросы
- ✅ HTTPS из коробки
- ✅ Логи и мониторинг
- ✅ Auto-deploy

### Что входит бесплатно:
- **Compute**: До 3 проектов
- **Traffic**: Неограниченно
- **Storage**: Нет (тебе не нужно, rules-based!)
- **Deployment**: Unlimited

---

## 🔧 Troubleshooting

### Ошибка: "Runtime incompatible"
```bash
# Обновить зависимости
cargo update shuttle-runtime shuttle-axum
```

### Ошибка: "Not logged in"
```bash
cargo shuttle login
```

### Ошибка: "Project not found"
```bash
# Создать проект
cargo shuttle project start
```

### Порт занят локально
```bash
# Найти процесс
lsof -i :8000
# Убить процесс
kill -9 <PID>
```

---

## 📝 Checklist для деплоя

- [ ] `cargo shuttle login` (авторизация)
- [ ] `cargo shuttle project start` (создание проекта)
- [ ] `cargo shuttle deploy` (деплой)
- [ ] Проверить https://your-app.shuttleapp.rs/health
- [ ] Протестировать /decide endpoint
- [ ] Настроить CI/CD (опционально)

---

## 🎯 Next Steps

### После деплоя:

1. **Получи URL**
   ```
   https://ai-recipe-engine.shuttleapp.rs
   ```

2. **Подключи Frontend**
   ```typescript
   const API_URL = "https://ai-recipe-engine.shuttleapp.rs";
   
   async function decide(input) {
     const response = await fetch(`${API_URL}/decide`, {
       method: 'POST',
       headers: { 'Content-Type': 'application/json' },
       body: JSON.stringify(input)
     });
     return response.json();
   }
   ```

3. **Настрой CORS (если нужно)**
   Добавь в `main.rs`:
   ```rust
   use tower_http::cors::CorsLayer;
   
   let router = Router::new()
       // ... routes
       .layer(CorsLayer::permissive());
   ```

---

## 🚀 Готов к деплою!

```bash
# Шаг 1: Логин
cargo shuttle login

# Шаг 2: Создать проект
cargo shuttle project start

# Шаг 3: Деплой!
cargo shuttle deploy

# 🎉 Готово!
```

Твой AI Decision Engine будет доступен в интернете через ~30 секунд!

---

**Документация Shuttle:** https://docs.shuttle.dev

**Dashboard:** https://console.shuttle.dev

**Support:** https://discord.gg/shuttle
