# AI Kitchen Assistant - Simple LLM Implementation

**Простая собственная LLM модель на Rust** для анализа кухонных данных и принятия решений.

## 🧠 Архитектура

Упрощённый Transformer с:
- **Multi-Head Attention** (4 головы)
- **Feed-Forward Networks**
- **Positional Encoding** (sinusoidal)
- **Vocabulary** (~60 токенов для кухонной тематики)
- **64-dim embeddings**
- **2 transformer layers**

## 📦 Структура проекта

```
rust-src/
  ├── main.rs         # Shuttle API + endpoints
  ├── types.rs        # Типы данных (Decision, Action, etc)
  ├── model.rs        # SimpleLLM: Transformer архитектура
  ├── engine.rs       # Гибридный движок (Rules + LLM)
  └── training.rs     # Обучение на кухонном домене
```

## 🚀 Запуск

### Локально

```bash
# Установить Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Установить Shuttle CLI
cargo install cargo-shuttle

# Собрать проект
cargo build --release

# Запустить тесты
cargo test

# Запустить локально (Shuttle)
cargo shuttle run
```

### API Endpoints

```bash
# Health check
curl http://localhost:8000/health

# Принять решение
curl -X POST http://localhost:8000/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [...],
    "recipe_catalog": [...],
    "recipe_matches": [...],
    "weekly_budget": {"weekly_limit": 100, "spent": 50, "currency": "USD"}
  }'

# Анализ с LLM (экспериментально)
curl -X POST http://localhost:8000/analyze \
  -H "Content-Type: application/json" \
  -d '{ ... }'

# Примеры
curl http://localhost:8000/examples
```

## 🧪 Компоненты модели

### 1. Vocabulary (Токенизация)
```rust
let vocab = Vocabulary::new();
let tokens = vocab.encode("fridge tomato cheese");
// -> [4, 7, 9] (примерные ID токенов)
```

### 2. SimpleLLM (Transformer)
```rust
let config = ModelConfig::default();
let model = SimpleLLM::new(config);
let output = model.forward(&token_ids);
```

### 3. Decision Engine (Hybrid)
```rust
let engine = DecisionEngine::new();
let response = engine.decide(&input);
// -> EngineResponse { decision: RecipeReadyToCook, ... }
```

### 4. Training (Fine-tuning)
```rust
let trainer = Trainer::new(model, vocab, config);
let losses = trainer.train();
// -> [2.5, 2.1, 1.8, 1.5, ...]
```

## 🎯 Особенности реализации

### ✅ Что реализовано

- **Multi-Head Attention** с scaled dot-product
- **Feed-Forward Networks** с ReLU активацией
- **Sinusoidal Position Embeddings**
- **Greedy Decoding** для генерации
- **Softmax** для вероятностей
- **Residual Connections** в transformer блоках
- **Vocabulary** для cooking domain
- **Cross-Entropy Loss** для обучения

### ⚠️ Упрощения (для образовательных целей)

- Нет полного backpropagation (нужен autograd)
- Нет layer normalization
- Нет dropout для regularization
- Простой greedy decoding (без beam search)
- Малый размер модели (64-dim embeddings)
- Нет сохранения/загрузки весов

### 🚀 Для production

Для полноценной LLM нужно добавить:
- **Autograd**: `tch-rs` (PyTorch bindings) или `candle` (Hugging Face)
- **Layer Normalization**
- **Dropout**
- **Weight initialization** (Xavier/He)
- **Gradient clipping**
- **Learning rate scheduling**
- **Checkpointing**
- **Distributed training**

## 📊 Пример работы

### Input
```json
{
  "fridge_items": [
    {"id": "1", "name": "pasta", "quantity": 500, "unit": "g"},
    {"id": "2", "name": "eggs", "quantity": 6, "unit": "pcs"}
  ],
  "recipe_matches": [
    {"recipe_id": "carbonara", "missing_ingredients": 0}
  ]
}
```

### Output
```json
{
  "success": true,
  "decision": "RecipeReadyToCook",
  "context": {
    "fridge_items": 2,
    "matched_recipes": 1,
    "recipe_id": "carbonara"
  },
  "suggested_actions": ["CookRecipe"],
  "priority": "high"
}
```

## 🔬 Технические детали

### Attention Mechanism
```
Q = X · W_q    (query)
K = X · W_k    (key)
V = X · W_v    (value)

Attention(Q,K,V) = softmax(QK^T / √d_k) · V
```

### Feed-Forward
```
FFN(x) = ReLU(xW_1 + b_1)W_2 + b_2
```

### Position Encoding
```
PE(pos, 2i)   = sin(pos / 10000^(2i/d))
PE(pos, 2i+1) = cos(pos / 10000^(2i/d))
```

## 🎓 Обучение

```rust
use ai_recipe_llm::training::*;

let (model, vocab) = create_pretrained_kitchen_model();
let config = TrainingConfig {
    learning_rate: 0.001,
    num_epochs: 50,
    batch_size: 4,
};

let mut trainer = Trainer::new(model, vocab, config);
let losses = trainer.train();

// Test
let result = trainer.test("fridge pasta eggs");
println!("Prediction: {}", result);
```

## 🌐 Deploy на Shuttle

```bash
# Deploy в production
cargo shuttle deploy

# Получить URL
# https://ai-recipe-llm.shuttleapp.rs

# Проверить
curl https://ai-recipe-llm.shuttleapp.rs/health
```

## 📈 Производительность

- **Inference**: ~10-50ms на CPU
- **Training**: зависит от размера данных
- **Memory**: ~10-50MB для малой модели

## 🔮 Дальнейшее развитие

1. **Полный backprop** с `tch-rs` или `candle`
2. **Pre-training** на большом dataset рецептов
3. **Fine-tuning** на конкретной кухне пользователя
4. **Multi-lingual** support (Rust, Polish, English)
5. **Reinforcement Learning** для улучшения решений
6. **Quantization** для мобильных устройств

## 📚 Ресурсы

- [Attention Is All You Need](https://arxiv.org/abs/1706.03762)
- [The Illustrated Transformer](http://jalammar.github.io/illustrated-transformer/)
- [Rust ML Book](https://github.com/rust-ml/book)

## 🤝 Contributing

Это учебный проект. Для production используйте:
- [candle](https://github.com/huggingface/candle) - Hugging Face ML framework
- [tch-rs](https://github.com/LaurentMazare/tch-rs) - PyTorch bindings
- [burn](https://github.com/tracel-ai/burn) - Deep learning framework

---

**Note**: Это упрощённая образовательная реализация LLM. Для production используйте проверенные библиотеки!
