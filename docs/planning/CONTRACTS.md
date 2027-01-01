# Contratos entre áreas

- Organización y fundación — el binario Linux y la biblioteca Android inician la misma aplicación. Cada plataforma aporta database_path.
- Contratos y modelos — game::models expone definiciones, instancias y progreso. Las referencias usan identificadores estables.
- Persistencia — ProfileRepository recibe perfiles y resultados únicos. Las migraciones son incrementales. Nunca reemplazar una base ilegible.
- Catálogo y navegación — GameCatalog::load valida contenido y sections ofrece categorías y detalles para las pantallas. El menú solicita cambios al repositorio fuera del hilo gráfico.
- Arte clásico y ambientación — el identificador selecciona sprite, anclaje y animación. Reaccionar a GameEvent sin alterar el dominio.
- Mundo y movimiento, combate y hordas — GameSession procesa PlayerCommand en pasos fijos. SessionSnapshot expone el estado observable. El coordinador amplía los contratos antes de activar cada módulo.
- Habilidades y economía y defensas — aplicar efectos y transacciones en la simulación. El cliente muestra el resultado confirmado.
- Partida individual — al terminar se entrega MatchResult una sola vez por identificador. Al abandonar se descarta el estado temporal.
- LAN — validar versión y catálogo, enviar comandos al anfitrión y replicar instantáneas. Reservar plazas 90 segundos.
- Distribución — validar artefacto y registrar dispositivos, compilación y resultados reales.
