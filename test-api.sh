#!/bin/bash
# Test script for AI Recipe Engine API

echo "🧪 Testing AI Recipe Engine API..."
echo ""

BASE_URL="${1:-http://localhost:8000}"

echo "📡 Base URL: $BASE_URL"
echo ""

# Test 1: Health check
echo "1️⃣  Testing /health endpoint..."
curl -s "$BASE_URL/health" | jq .
echo ""

# Test 2: Root endpoint
echo "2️⃣  Testing / endpoint..."
curl -s "$BASE_URL/" | jq .
echo ""

# Test 3: Decision - Ingredients Expiring
echo "3️⃣  Testing /decide - Ingredients Expiring Soon..."
curl -s -X POST "$BASE_URL/decide" \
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
  }' | jq .
echo ""

# Test 4: Decision - Budget Warning
echo "4️⃣  Testing /decide - Budget Warning..."
curl -s -X POST "$BASE_URL/decide" \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [],
    "recipe_catalog": [],
    "recipe_matches": [],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 85.0,
      "currency": "USD"
    }
  }' | jq .
echo ""

# Test 5: Decision - Recipe Ready
echo "5️⃣  Testing /decide - Recipe Ready to Cook..."
curl -s -X POST "$BASE_URL/decide" \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [
      {
        "id": "1",
        "name": "pasta",
        "quantity": 500.0,
        "unit": "g",
        "added_at": "2025-12-25T00:00:00Z"
      },
      {
        "id": "2",
        "name": "eggs",
        "quantity": 6.0,
        "unit": "pcs",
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
        "available_ingredients": 2,
        "missing_ingredients": 0,
        "missing_items": []
      }
    ],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 30.0,
      "currency": "USD"
    }
  }' | jq .
echo ""

# Test 6: Examples endpoint
echo "6️⃣  Testing /examples endpoint..."
curl -s "$BASE_URL/examples" | jq '.examples | length'
echo " example scenarios returned"
echo ""

echo "✅ All tests completed!"
echo ""
echo "📊 Usage:"
echo "  ./test-api.sh                      # Test localhost"
echo "  ./test-api.sh https://your-app.shuttleapp.rs  # Test production"
