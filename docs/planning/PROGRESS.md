# Estado de la primera entrega

## Responsables y resultados

- Coordinador — 00, 01A/01C, contratos y unión de la aplicación. Registro de perfil, navegación, selección, especialización, ajustes, HUD y resultados en src/screens. Escritura compartida reservada al coordinador.
- Android — 01B/01D y prototipo de presentación. Compilación y empaquetado ARM64, manifiesto, automatización y matrices de píxeles en src/presentation/art.rs.
- Perfil — 02A, 03, 10B y 11A/11B. SQLite, experiencia, especialización, lógica de habilidades y comercio.
- Catálogo — 02B a 02D, 04, 09C y arena. Validación de datos RON, aparición escalonada, combate de práctica y proyectiles ácidos. El coordinador autorizó el dibujo del ácido en screens/gameplay.rs y el módulo game/arena.rs.

## Verificación

- Compilaciones Linux y Android de depuración. La firma local es para pruebas. Quedan pendientes la instalación en un teléfono real y las mediciones de rendimiento.
- Las pruebas en tests/ cubren catálogo, perfiles, migraciones, progresión, habilidades, comercio, combate y oleadas. La práctica usa 30 pasos por segundo y hasta 25 enemigos simultáneos.
- El catálogo y los modelos incluyen el contenido previsto. El cliente de práctica utiliza una selección de armas que cambia con la oleada, una arena sin obstáculos interiores y descansos de cinco segundos.
- La experiencia es provisional. Cada 1.000 puntos se sube un nivel. Un resultado genera 20 puntos por ronda, 5 por baja, 30 por reanimación y 250 por victoria. El prototipo acredita la maestría al arma final.

## Pendiente de integración

- Terminar arte y animaciones, accesibilidad, comparación de equipo, perfiles de calidad y controles configurables. Los ajustes de audio y FPS se almacenan para su integración posterior.
- Completar el mapa, navegación, inventario, reanimación, ataques especiales y balance. Conectar compras, botín, mutaciones, potenciadores, construcción y electricidad.
- Consolidar arena y sesión autoritativa antes de añadir LAN. El contrato de sesión aún solo procesa movimiento. La opción LAN permanece desactivada.
- Audio, efectos avanzados, pruebas físicas y publicación pertenecen a hitos posteriores. No hay guardado de partidas en curso.

## Evidencia local 0.0.1

Pasaron once pruebas del núcleo, Clippy sin características gráficas y la comprobación de formato. Linux con Xvfb y Vulkan por software permitió crear perfil, navegar por el arsenal, seleccionar personaje y entrar en la arena. La pantalla inicial tras reiniciar coincidió con la del perfil guardado. En la APK se verificaron ARM64, punto de entrada nativo, alineación de 16 KiB y firma v3.
