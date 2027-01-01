# Arquitectura

Un paquete Rust 2024 con biblioteca compartida para Linux y Android. La aplicación conecta las pantallas y la presentación con los adaptadores de almacenamiento, plataforma y entrada. El dominio game funciona sin ventana ni SQLite. Las definiciones de catálogo son comunes a todas las partidas. Las instancias se crean por sesión y solo se guarda el progreso del usuario.

El servidor local será la única autoridad desde el modo individual. LAN sustituirá el origen de los comandos y replicará el resultado. Las partículas y los sonidos se generan en cada cliente.
