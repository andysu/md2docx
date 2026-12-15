#!/usr/bin/env bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

VENV_DIR="${VENV_DIR:-.venv}"
PYTHON_BIN="${PYTHON_BIN:-python3}"

if ! command -v "$PYTHON_BIN" >/dev/null 2>&1; then
    echo "Помилка: інтерпретатор '$PYTHON_BIN' не знайдено."
    exit 1
fi

echo "=== [1/4] Створення чистого віртуального середовища ($VENV_DIR) ==="
"$PYTHON_BIN" -m venv --clear "$VENV_DIR"

VENV_PY="$VENV_DIR/bin/python"
VENV_PIP="$VENV_DIR/bin/pip"

echo "=== [2/4] Оновлення pip та встановлення залежностей з requirements.txt ==="
"$VENV_PY" -m pip install --upgrade pip
"$VENV_PIP" install -r requirements.txt

echo "=== [3/4] Перевірка CLI md2docx.py ==="
"$VENV_PY" md2docx.py --help >/dev/null
echo "  [*] md2docx.py --help: OK"

echo "=== [4/4] Прогін Python-тестів ==="
"$VENV_PY" -m unittest discover -s tests -v

echo ""
echo "Готово! Для активації середовища виконайте:"
echo "  source $VENV_DIR/bin/activate"
