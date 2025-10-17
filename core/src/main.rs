use clap::{Parser, Subcommand};
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc::channel;
use tera::{Context, Tera};
use tokio::task;

#[derive(Parser)]
#[command(name = "dockai")]
#[command(about = "DockAI - Automatización de entornos Docker con IA")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inicializar el proyecto y generar configuración Docker
    Init,
    /// Iniciar los contenedores y el watcher
    Start,
    /// Detener los contenedores
    Stop,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            println!("Inicializando DockAI...");
            // Lógica para init
            init_project().await;
        }
        Commands::Start => {
            println!("Iniciando contenedores...");
            // Lógica para start
            start_containers().await;
        }
        Commands::Stop => {
            println!("Deteniendo contenedores...");
            // Lógica para stop
            stop_containers().await;
        }
    }
}

async fn init_project() {
    // Detectar estructura del proyecto
    let project_info = detect_project().await;
    println!("Proyecto detectado: {:?}", project_info);

    // Enviar a Python Brain para generar receta
    let recipe = generate_recipe(&project_info).await;
    println!("Receta generada: {:?}", recipe);

    // Generar archivos
    generate_files(&recipe).await;
}

async fn detect_project() -> serde_json::Value {
    // Lógica avanzada de detección
    let mut project_info = serde_json::json!({});

    // Detectar lenguaje y framework basado en archivos
    if Path::new("package.json").exists() {
        project_info["language"] = "javascript".into();
        project_info["package_manager"] = "npm".into();

        // Leer package.json para detectar framework
        if let Ok(content) = std::fs::read_to_string("package.json") {
            if content.contains("express") {
                project_info["framework"] = "express".into();
            } else if content.contains("nestjs") {
                project_info["framework"] = "nestjs".into();
            } else {
                project_info["framework"] = "node".into();
            }
        }
    } else if Path::new("Gemfile").exists() {
        project_info["language"] = "ruby".into();
        project_info["package_manager"] = "bundler".into();
        project_info["framework"] = "rails".into();
    } else if Path::new("requirements.txt").exists() {
        project_info["language"] = "python".into();
        project_info["package_manager"] = "pip".into();

        // Leer requirements.txt para detectar framework
        if let Ok(content) = std::fs::read_to_string("requirements.txt") {
            if content.contains("django") {
                project_info["framework"] = "django".into();
            } else if content.contains("flask") {
                project_info["framework"] = "flask".into();
            } else {
                project_info["framework"] = "python".into();
            }
        }
    } else if Path::new("composer.json").exists() {
        project_info["language"] = "php".into();
        project_info["package_manager"] = "composer".into();
        project_info["framework"] = "laravel".into();
    } else if Path::new("go.mod").exists() {
        project_info["language"] = "go".into();
        project_info["package_manager"] = "go".into();
        project_info["framework"] = "go".into();
    }

    // Detectar base de datos
    if Path::new("config/database.yml").exists() || Path::new("db/schema.rb").exists() {
        project_info["database"] = "postgresql".into();
    } else if Path::new("settings.py").exists() {
        // Para Django, verificar configuración de BD
        project_info["database"] = "postgresql".into(); // Default para Django
    }

    // Detectar puertos y comandos de entrada
    match project_info.get("framework").and_then(|f| f.as_str()) {
        Some("rails") => {
            project_info["entry_command"] = "bundle exec rails s -b 0.0.0.0".into();
            project_info["ports"] = serde_json::json!([3000]);
        }
        Some("django") => {
            project_info["entry_command"] = "python manage.py runserver 0.0.0.0:8000".into();
            project_info["ports"] = serde_json::json!([8000]);
        }
        Some("express") => {
            project_info["entry_command"] = "npm start".into();
            project_info["ports"] = serde_json::json!([3000]);
        }
        Some("nestjs") => {
            project_info["entry_command"] = "npm run start:dev".into();
            project_info["ports"] = serde_json::json!([3000]);
        }
        _ => {
            project_info["entry_command"] = "echo 'Framework no detectado'".into();
            project_info["ports"] = serde_json::json!([3000]);
        }
    }

    project_info
}

async fn generate_recipe(project_info: &serde_json::Value) -> serde_json::Value {
    // Verificar si el servicio Python está corriendo
    if !is_brain_service_running().await {
        println!("Iniciando servicio DockAI Brain...");
        start_brain_service().await;
        // Esperar a que el servicio esté listo
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
    }

    // Comunicación con Python Brain
    let client = reqwest::Client::new();
    let response = client
        .post("http://localhost:5050/generate-recipe")
        .json(project_info)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                resp.json().await.unwrap_or_else(|_| generate_fallback_recipe(project_info))
            } else {
                println!("Error en respuesta del Brain service: {}", resp.status());
                generate_fallback_recipe(project_info)
            }
        }
        Err(e) => {
            println!("Error conectando con Brain service: {}", e);
            generate_fallback_recipe(project_info)
        }
    }
}

async fn is_brain_service_running() -> bool {
    let client = reqwest::Client::new();
    match client.get("http://localhost:5050/health").send().await {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

async fn start_brain_service() {
    // Iniciar el servicio Python en background
    tokio::spawn(async {
        let output = std::process::Command::new("python")
            .args(&["../brain/app/main.py"])
            .current_dir("../brain")
            .spawn();

        match output {
            Ok(_) => println!("Servicio Brain iniciado"),
            Err(e) => eprintln!("Error iniciando servicio Brain: {}", e),
        }
    });
}

fn generate_fallback_recipe(project_info: &serde_json::Value) -> serde_json::Value {
    // Receta básica como fallback
    let _language = project_info.get("language").and_then(|v| v.as_str()).unwrap_or("unknown");
    let _framework = project_info.get("framework").and_then(|v| v.as_str()).unwrap_or("");
    let entry_command = project_info.get("entry_command").and_then(|v| v.as_str()).unwrap_or("echo 'No command specified'");
    let binding = vec![];
    let ports = project_info.get("ports").and_then(|v| v.as_array()).unwrap_or(&binding);

    let dockerfile = format!(
        "FROM ubuntu:20.04\nWORKDIR /app\nCOPY . .\nCMD {}",
        entry_command
    );

    let mut compose = "version: '3.8'\nservices:\n  app:\n    build: .\n".to_string();

    if !ports.is_empty() {
        compose.push_str("    ports:\n");
        for port in ports {
            if let Some(port_num) = port.as_i64() {
                compose.push_str(&format!("      - '{}:{}'\n", port_num, port_num));
            }
        }
    }

    compose.push_str("    volumes:\n      - .:/app\n");

    serde_json::json!({
        "dockerfile": dockerfile,
        "docker_compose": compose,
        "optimizations": ["Receta básica de fallback"]
    })
}

async fn generate_files(recipe: &serde_json::Value) {
    let tera = Tera::new("../templates/*.tera").unwrap();

    // Preparar contexto para las plantillas
    let mut context = Context::new();

    // Extraer información del recipe
    if let Some(language) = recipe.get("language").and_then(|v| v.as_str()) {
        context.insert("language", language);
    }
    if let Some(framework) = recipe.get("framework").and_then(|v| v.as_str()) {
        context.insert("framework", framework);
    }
    if let Some(package_manager) = recipe.get("package_manager").and_then(|v| v.as_str()) {
        context.insert("package_manager", package_manager);
    }
    if let Some(database) = recipe.get("database").and_then(|v| v.as_str()) {
        context.insert("database", database);
    }
    if let Some(entry_command) = recipe.get("entry_command").and_then(|v| v.as_str()) {
        context.insert("entry_command", entry_command);
    }
    if let Some(ports) = recipe.get("ports").and_then(|v| v.as_array()) {
        let port_nums: Vec<i64> = ports.iter().filter_map(|p| p.as_i64()).collect();
        context.insert("ports", &port_nums);
    }

    // Determinar imagen base
    let base_image = match recipe.get("language").and_then(|v| v.as_str()) {
        Some("ruby") => "ruby:3.2.2",
        Some("python") => "python:3.11",
        Some("javascript") => "node:18",
        Some("php") => "php:8.2",
        Some("go") => "golang:1.20",
        _ => "ubuntu:20.04",
    };
    context.insert("base_image", base_image);

    // Generar Dockerfile
    let dockerfile = tera.render("dockerfile.tera", &context).unwrap();
    std::fs::write("Dockerfile", dockerfile).unwrap();
    println!("Dockerfile generado");

    // Generar docker-compose.yml
    let compose = tera.render("docker-compose.tera", &context).unwrap();
    std::fs::write("docker-compose.yml", compose).unwrap();
    println!("docker-compose.yml generado");

    // Generar scripts auxiliares si es necesario
    generate_scripts(recipe).await;
}

async fn generate_scripts(recipe: &serde_json::Value) {
    // Generar entrypoint.sh si es necesario
    if recipe.get("framework").and_then(|v| v.as_str()) == Some("rails") {
        let entrypoint = r#"#!/bin/bash
set -e

# Wait for database
until PGPASSWORD=$POSTGRES_PASSWORD psql -h "$POSTGRES_HOST" -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c '\q'; do
  >&2 echo "Postgres is unavailable - sleeping"
  sleep 1
done

>&2 echo "Postgres is up - executing command"

# Run migrations
bundle exec rails db:migrate

# Execute the main command
exec "$@"
"#;
        std::fs::write("entrypoint.sh", entrypoint).unwrap();
        // Hacer ejecutable
        std::process::Command::new("chmod")
            .arg("+x")
            .arg("entrypoint.sh")
            .output()
            .unwrap();
    }
}

async fn start_containers() {
    // Iniciar contenedores con docker-compose
    let output = std::process::Command::new("docker-compose")
        .arg("up")
        .arg("-d")
        .output()
        .expect("Error al iniciar contenedores");

    if output.status.success() {
        println!("Contenedores iniciados exitosamente");
        // Iniciar watcher en una tarea separada
        task::spawn(async {
            start_watcher().await;
        });
    } else {
        eprintln!("Error al iniciar contenedores: {}", String::from_utf8_lossy(&output.stderr));
    }
}

async fn stop_containers() {
    // Detener contenedores con docker-compose
    let output = std::process::Command::new("docker-compose")
        .arg("down")
        .output()
        .expect("Error al detener contenedores");

    if output.status.success() {
        println!("Contenedores detenidos exitosamente");
    } else {
        eprintln!("Error al detener contenedores: {}", String::from_utf8_lossy(&output.stderr));
    }
}

async fn start_watcher() {
    let (tx, rx) = channel();

    let mut watcher = RecommendedWatcher::new(tx, Config::default()).unwrap();

    watcher.watch(Path::new("."), RecursiveMode::Recursive).unwrap();

    println!("Watcher iniciado. Monitoreando cambios...");

    loop {
        match rx.recv() {
            Ok(Ok(event)) => {
                println!("Cambio detectado: {:?}", event);
                handle_change(event).await;
            }
            Ok(Err(e)) => println!("Error en evento del watcher: {:?}", e),
            Err(e) => println!("Error en watcher: {:?}", e),
        }
    }
}

async fn handle_change(event: notify::Event) {
    for path in &event.paths {
        let path_str = path.to_string_lossy();

        if path_str.contains("package.json") || path_str.contains("Gemfile") || path_str.contains("requirements.txt") {
            println!("Cambio en dependencias detectado. Reconstruyendo contenedores...");
            rebuild_containers().await;
        } else if path_str.ends_with(".rs") || path_str.ends_with(".py") || path_str.ends_with(".js") || path_str.ends_with(".rb") {
            println!("Cambio en código fuente detectado. Reiniciando aplicación...");
            restart_app().await;
        } else if path_str.contains("db/migrate") || path_str.contains("migrations") {
            println!("Cambio en migraciones detectado. Ejecutando migraciones...");
            run_migrations().await;
        }
    }
}

async fn rebuild_containers() {
    let output = std::process::Command::new("docker-compose")
        .args(&["up", "--build", "-d"])
        .output()
        .expect("Error al reconstruir contenedores");

    if output.status.success() {
        println!("Contenedores reconstruidos exitosamente");
    } else {
        eprintln!("Error al reconstruir contenedores: {}", String::from_utf8_lossy(&output.stderr));
    }
}

async fn restart_app() {
    let output = std::process::Command::new("docker-compose")
        .args(&["restart", "app"])
        .output()
        .expect("Error al reiniciar aplicación");

    if output.status.success() {
        println!("Aplicación reiniciada exitosamente");
    } else {
        eprintln!("Error al reiniciar aplicación: {}", String::from_utf8_lossy(&output.stderr));
    }
}

async fn run_migrations() {
    // Detectar el tipo de framework para ejecutar el comando correcto
    let framework = detect_framework_from_files().await;

    let migration_command = match framework.as_str() {
        "rails" => vec!["exec", "app", "bundle", "exec", "rails", "db:migrate"],
        "django" => vec!["exec", "app", "python", "manage.py", "migrate"],
        "laravel" => vec!["exec", "app", "php", "artisan", "migrate"],
        _ => {
            println!("Framework no reconocido para migraciones: {}", framework);
            return;
        }
    };

    let output = std::process::Command::new("docker-compose")
        .args(&migration_command)
        .output()
        .expect("Error al ejecutar migraciones");

    if output.status.success() {
        println!("Migraciones ejecutadas exitosamente");
    } else {
        eprintln!("Error al ejecutar migraciones: {}", String::from_utf8_lossy(&output.stderr));
    }
}

async fn detect_framework_from_files() -> String {
    if Path::new("Gemfile").exists() {
        "rails".to_string()
    } else if Path::new("manage.py").exists() {
        "django".to_string()
    } else if Path::new("artisan").exists() {
        "laravel".to_string()
    } else {
        "unknown".to_string()
    }
}