from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
import openai
import os
import yaml
import json
from typing import Dict, Any

app = FastAPI(title="DockAI Brain", description="Módulo inteligente para análisis de proyectos y generación de recetas Docker")

# Configurar OpenAI (usar variable de entorno)
openai.api_key = os.getenv("OPENAI_API_KEY", "")

class ProjectInfo(BaseModel):
    language: str
    framework: str = ""
    package_manager: str = ""
    database: str = ""
    entry_command: str = ""
    ports: list[int] = []

class RecipeResponse(BaseModel):
    dockerfile: str
    docker_compose: str
    optimizations: list[str] = []

@app.post("/generate-recipe", response_model=RecipeResponse)
async def generate_recipe(project_info: ProjectInfo):
    """
    Genera una receta Docker optimizada basada en la información del proyecto
    """
    try:
        # Usar IA para generar receta inteligente
        recipe = await generate_smart_recipe(project_info.dict())
        return RecipeResponse(**recipe)
    except Exception as e:
        # Fallback a receta básica si falla la IA
        recipe = generate_basic_recipe(project_info.dict())
        return RecipeResponse(**recipe)

async def generate_smart_recipe(project_data: Dict[str, Any]) -> Dict[str, Any]:
    """
    Usa OpenAI para generar una receta inteligente y optimizada
    """
    if not openai.api_key:
        return generate_basic_recipe(project_data)

    prompt = f"""
    Analiza este proyecto y genera una configuración Docker optimizada:

    Proyecto: {json.dumps(project_data, indent=2)}

    Genera una respuesta JSON con:
    - dockerfile: Contenido completo del Dockerfile optimizado
    - docker_compose: Contenido completo del docker-compose.yml
    - optimizations: Lista de optimizaciones aplicadas

    Consideraciones:
    - Hot reload funcional
    - Base de datos apropiada
    - Caching de dependencias
    - Puertos correctos
    - Volúmenes para desarrollo
    - Variables de entorno necesarias
    """

    try:
        response = await openai.ChatCompletion.acreate(
            model="gpt-4",
            messages=[{"role": "user", "content": prompt}],
            temperature=0.3,
            max_tokens=2000
        )

        result = json.loads(response.choices[0].message.content)
        return result
    except Exception as e:
        print(f"Error con OpenAI: {e}")
        return generate_basic_recipe(project_data)

def generate_basic_recipe(project_data: Dict[str, Any]) -> Dict[str, Any]:
    """
    Genera una receta básica sin IA
    """
    language = project_data.get("language", "")
    framework = project_data.get("framework", "")
    database = project_data.get("database", "")
    entry_command = project_data.get("entry_command", "")
    ports = project_data.get("ports", [3000])

    # Generar Dockerfile básico
    dockerfile = generate_basic_dockerfile(language, framework, entry_command)

    # Generar docker-compose básico
    docker_compose = generate_basic_compose(language, framework, database, ports)

    return {
        "dockerfile": dockerfile,
        "docker_compose": docker_compose,
        "optimizations": ["Configuración básica generada"]
    }

def generate_basic_dockerfile(language: str, framework: str, entry_command: str) -> str:
    base_images = {
        "ruby": "ruby:3.2.2",
        "python": "python:3.11",
        "javascript": "node:18",
        "php": "php:8.2",
        "go": "golang:1.20"
    }

    base_image = base_images.get(language, "ubuntu:20.04")

    dockerfile = f"FROM {base_image}\n\nWORKDIR /app\n\n"

    if language == "javascript":
        dockerfile += "COPY package*.json ./\nRUN npm install\n"
    elif language == "ruby":
        dockerfile += "COPY Gemfile* ./\nRUN bundle install\n"
    elif language == "python":
        dockerfile += "COPY requirements.txt ./\nRUN pip install -r requirements.txt\n"

    dockerfile += "COPY . .\n\n"

    if framework == "rails":
        dockerfile += "RUN bundle exec rails db:create\n"

    dockerfile += f"CMD {entry_command}"

    return dockerfile

def generate_basic_compose(language: str, framework: str, database: str, ports: list) -> str:
    compose = "version: '3.8'\n\nservices:\n  app:\n    build: .\n"

    if ports:
        compose += "    ports:\n"
        for port in ports:
            compose += f"      - '{port}:{port}'\n"

    compose += "    volumes:\n      - .:/app\n"

    if database == "postgresql":
        compose += "    depends_on:\n      - db\n"
        if framework == "rails":
            compose += "    environment:\n      - DATABASE_URL=postgres://postgres:postgres@db:5432/app_development\n"
        elif framework == "django":
            compose += "    environment:\n      - DATABASE_URL=postgres://postgres:postgres@db:5432/app\n"

        compose += "\n  db:\n    image: postgres:14\n    environment:\n      POSTGRES_USER: postgres\n      POSTGRES_PASSWORD: postgres\n"
        if framework == "rails":
            compose += "      POSTGRES_DB: app_development\n"
        compose += "    volumes:\n      - postgres_data:/var/lib/postgresql/data\n\nvolumes:\n  postgres_data:"

    return compose

@app.get("/health")
async def health_check():
    return {"status": "healthy", "service": "dockai-brain"}

if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=5050)