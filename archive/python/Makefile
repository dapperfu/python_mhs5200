.PHONY: all
all: docs

# Virtual environment setup
venv:
	python3 -m venv venv
	venv/bin/pip install --upgrade pip setuptools wheel
	venv/bin/pip install -e ".[dev]"

# Development dependencies
.PHONY: install-dev
install-dev: venv
	venv/bin/pip install -e ".[dev]"

# Linting and formatting
.PHONY: lint
lint: venv
	venv/bin/ruff check .

.PHONY: format
format: venv
	venv/bin/ruff format .

.PHONY: type-check
type-check: venv
	venv/bin/mypy mhs5200/ --exclude mhs5200/_version.py

.PHONY: check-all
check-all: lint type-check

# Fix linting issues automatically
.PHONY: fix
fix: venv
	venv/bin/ruff check --fix .
	venv/bin/ruff format .

docs:
	jupyter-nbconvert --ExecutePreprocessor.enabled=True --ExecutePreprocessor.timeout=600 --execute --inplace README.ipynb
	jupyter-nbconvert --to markdown --output=README.md README.ipynb

.PHONY: test
test: venv
	venv/bin/pytest

.PHONY: test-html
test-html: venv
	venv/bin/pytest --html=test-artifacts/test_artifact.html --self-contained-html

dist: venv
	venv/bin/pip install --upgrade build
	venv/bin/python -m build

.PHONY: clean
clean:
	rm -rf dist
	rm -rf build
	rm -rf *.egg-info
	rm -rf test-artifacts
	rm -rf venv
