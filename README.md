# DockAI

DockAI es un asistente técnico inteligente que automatiza la configuración de entornos Docker para proyectos backend. Utiliza un enfoque híbrido con Rust para el rendimiento y Python con IA para la inteligencia.

## 🚀 Características

- **Detección automática** de frameworks y tecnologías
- **Generación inteligente** de Dockerfiles y docker-compose.yml
- **Hot reload** en tiempo real
- **Migraciones automáticas** de base de datos
- **Watcher inteligente** que responde a cambios en el código
- **Soporte multi-framework**: Rails, Django, Express, NestJS, Laravel, Go
- **IA integrada** para optimizaciones contextuales

## 🏗️ Arquitectura

### DockAI Core (Rust)
- CLI robusta y rápida
- Detección de proyectos
- Watcher de archivos
- Gestión de contenedores

### DockAI Brain (Python)
- Análisis inteligente con IA
- Generación de recetas optimizadas
- API REST local

## 📦 Instalación

```bash
# Clonar el repositorio
git clone https://github.com/yourusername/dockai.git
cd dockai

# Instalar dependencias de Rust
cd core
cargo build --release

# Instalar dependencias de Python
cd ../brain
pip install -r requirements.txt

# Configurar variable de entorno para OpenAI (opcional)
export OPENAI_API_KEY="your-api-key"
```

## 🚀 Uso

### Inicializar un proyecto

```bash
# Navegar al directorio de tu proyecto
cd mi-proyecto

# Ejecutar DockAI desde el directorio raíz
../dockai/target/release/dockai init
```

Esto detectará automáticamente:
- Lenguaje (Ruby, Python, JavaScript, PHP, Go)
- Framework (Rails, Django, Express, etc.)
- Gestor de paquetes
- Base de datos
- Puertos necesarios

### Iniciar el entorno

```bash
dockai start
```

Inicia los contenedores con hot reload activado.

### Detener el entorno

```bash
dockai stop
```

Detiene todos los contenedores.

## 🔧 Comandos disponibles

- `dockai init` - Inicializa el proyecto y genera configuración Docker
- `dockai start` - Inicia contenedores y watcher
- `dockai stop` - Detiene contenedores

## 🧠 Funcionalidades del Watcher

El watcher monitorea cambios en tiempo real y responde automáticamente:

- **Cambios en dependencias** (`package.json`, `Gemfile`, `requirements.txt`) → Reconstrucción de contenedores
- **Cambios en código fuente** (`.js`, `.py`, `.rb`, etc.) → Reinicio de aplicación
- **Cambios en migraciones** → Ejecución automática de migraciones

## 🗄️ Bases de datos soportadas

- PostgreSQL (Rails, Django)
- MySQL (Laravel)
- SQLite (desarrollo)

## 🤖 IA integrada

DockAI utiliza OpenAI para generar configuraciones optimizadas. Si no tienes API key, funciona con recetas básicas predefinidas.

## 📁 Estructura del proyecto generado

```
tu-proyecto/
├── Dockerfile              # Generado por DockAI
├── docker-compose.yml      # Generado por DockAI
├── entrypoint.sh           # Script auxiliar (si es necesario)
└── ...tu código...
```

## 🔧 Configuración avanzada

### Variables de entorno

```bash
# Puerto del servicio Brain
export DOCKAI_BRAIN_PORT=5050

# API Key de OpenAI
export OPENAI_API_KEY="sk-..."
```

### Personalización de plantillas

Las plantillas se encuentran en `templates/` y usan el motor Tera para renderizado.

## 🐛 Solución de problemas

### El servicio Brain no inicia
```bash
# Verificar que Python esté instalado
python --version

# Instalar dependencias manualmente
cd brain && pip install -r requirements.txt
```

### Error de conexión con Docker
```bash
# Verificar que Docker esté corriendo
docker --version
docker-compose --version
```

### Watcher no detecta cambios
```bash
# Verificar permisos de archivos
ls -la
```

## 🤝 Contribuir

1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## 📄 Licencia

Este proyecto está bajo la Licencia MIT - ver el archivo [LICENSE](LICENSE) para más detalles.

## 🙏 Agradecimientos

- [Rust](https://www.rust-lang.org/) por el rendimiento
- [FastAPI](https://fastapi.tiangolo.com/) por la API
- [OpenAI](https://openai.com/) por la IA
- [Docker](https://www.docker.com/) por la containerización