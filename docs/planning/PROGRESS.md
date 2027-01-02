# Estado de la primera entrega

## Prototipo 0.0.11 · Incluye 0.0.10

- Construcción y entorno incorporan ocho planos, suministro por sector, dos puertas, reservas, barriles y peligros al Complejo Industrial 07. La geometría y los objetos se cargan desde data/maps/industrial_07.ron. Las dimensiones y entradas siguen siendo comunes al complejo.
- Presentación añade animaciones, equipo visible, indicadores de amenaza, guía de campo, carrera y esquive, mezcla estéreo de ocho voces y un resumen de la última partida. El historial de SQLite conserva su formato anterior.
- Pasaron 38 pruebas de lógica y Clippy. En Linux se comprobó la guía, la instalación y mejora de una barricada, la primera horda y los resultados. Se verificó salida estéreo con canales distintos y se repitió el combate sin sonido y con calidad mínima. Falta validar en un Android físico.

## Prototipo 0.0.9

- La IA investiga disparos y explosiones durante dos segundos. El Coloso prioriza defensas accesibles y los Blindados aceleran un 15 % a aliados cercanos con línea de visión.
- La selección ofrece tres dificultades y tres reglas de partida. Se incorporaron Asalto, Asedio, ritmo adaptativo y eventos en oleadas pares.
- Pasaron 34 pruebas de lógica y Clippy. En Linux se verificó el inicio con Soldado, Difícil y Frenesí. Quedan la validación en Android físico y, para 0.0.14, la selección de objetivos entre varios jugadores.

## Prototipo 0.0.8

- El agente de estados implementó siete efectos, pulsos, combinaciones y renovación. El de habilidades integró la nube, la limpieza, el dron y la torreta. El de presentación añadió las señales de estado y de invocación. Coordinación integró fuentes de daño, resistencias, defensas y ciclo de vida.
- Las pruebas cubren la cadencia tras reaplicar efectos, fuego y hielo, electrocución, armadura, Segunda oportunidad, propiedad y expiración de invocaciones. Se verificó en Linux el despliegue de la torreta y el desplazamiento del Ingeniero.
- La sesión es individual. Las interacciones con compañeros y las sinergias de grupo se validarán en la fase cooperativa. Falta comprobar la legibilidad en pantalla física.

## Prototipo 0.0.7

- El agente de planificación registró las 17 áreas en [Mecánicas](MECHANICS.md). El de física implementó el M79 y la fragmentación. El de interfaz integró el acceso rápido. Coordinación integró rayos, existencias, efectos, controles de calidad y publicación.
- Se verificaron 26 pruebas, incluidos el rebote, la coincidencia de la trayectoria prevista con la detonación, la colisión del M79 a alta velocidad, el daño por distancia y el consumo de objetos. En Linux se comprobó la previsualización y el uso de una placa durante una oleada.
- Falta probar la interacción multitáctil en Android físico. El daño de explosiones afecta a enemigos. Los muros bloquean la onda. La cobertura por estructuras destructibles, los materiales y los demás arrojadizos quedan en el plan.

## Prototipo 0.0.6

- [x] El agente de mapa amplió el complejo a 2520 × 1050 unidades, indexó los muros por sector y adaptó rutas, apariciones y construcción. El agente de arte preparó nueve suelos y el de efectos adaptó luces, partículas, defensas y estaciones a la cámara.
- [x] Coordinación integró seguimiento, minimapa, recompensas, estaciones y pruebas. La partida conserva la simulación fuera de cámara. Las nueve texturas se preparan al inicio. Se dibujan hasta cuatro suelos simultáneos y se omiten los objetos alejados.
- [x] Se verificaron las 72 entradas, estaciones, rutas entre sectores opuestos y recompensas únicas. En Linux se recorrió el trayecto de Central a Depósito y se comprobó el bloqueo de una construcción tras un muro.
- [ ] Probar los extremos del mapa y medir fluidez en Android físico. Ajustar la recompensa de exploración según el ritmo de las primeras oleadas.

## Prototipo 0.0.5

- [x] Combate. Coordinación integró desviación, recuperación de precisión, recarga visual, críticos y daño flotante. El agente de efectos añadió once perfiles de sonido y presupuestos de partículas según calidad.
- [x] Enemigos. El agente de IA incorporó flanqueo, ataques con aviso y variantes élite. El Verdugo cambia de fase al 40 % de vida y la Abominación al cruzar dos tercios y un tercio.
- [x] Controles. El agente de interfaz añadió ajustes táctiles, FPS y migración de SQLite. Se probó en Linux con un perfil anterior.
- [x] Balance inicial. Se conserva la tirada de $950 y la distribución de rarezas. Los 15 caminantes iniciales y la recompensa de oleada dan $1.250 antes de bonificaciones, suficiente para una tirada y munición. Las bajas críticas normales suman $20 y las élites $100 adicionales antes de multiplicadores. La probabilidad de élite empieza en 5 % en la cuarta oleada y alcanza 15 % en la 14. Se aplican la estabilidad del Soldado y el descuento del Ingeniero en el generador.
- [ ] Medir FPS en Android físico y probar controles multitáctiles. Revisar economía y supervivencia de los seis personajes en oleadas avanzadas tras pruebas de juego. El límite de FPS y la música siguen pendientes.

## Prototipo 0.0.4

- [Supervivencia continua](SURVIVAL.md). El agente de simulación integró las oleadas infinitas y los temporizadores. El de catálogo implementó las transacciones y la ruleta. El de interfaz sustituyó el campamento por controles de campo. Coordinación integró inventario, botín, construcción, datos y pruebas.
- En Linux se comprobó el inicio con perfil de la versión anterior, la colocación de una barricada durante la cuenta atrás y la llegada automática de la horda. Las pruebas del núcleo cubren daño durante construcción, reservas completas, rotación y paso a la oleada 11.
- La validación física de esta versión en Android y las mediciones de rendimiento siguen pendientes. La partida sigue siendo individual.

## Prototipo 0.0.3

- Mundo y navegación — el agente de catálogo desarrolló los diez tramos de muro en game/world, las colisiones, el campo compartido por la horda y la validación de trayectorias. Las estructuras siguen siendo destructibles. La ruta compartida considera el mapa fijo y los enemigos pueden atacar las defensas que se interpongan.
- Arte y presentación — el agente Android actualizó el suelo y las máscaras de luz. El coordinador integró la linterna, balizas, fogonazos, trazadoras, impactos y movimiento de sprites. La presentación reutiliza entidades de Bevy y limita los residuos a 32 manchas y 60 partículas simultáneas.
- Audio — el agente de perfil añadió ocho señales sintetizadas con AAudio y ALSA. El coordinador las conectó al combate, las compras, el menú y el resultado.
- Verificación del núcleo — 17 pruebas. La prueba de mundo verifica que una pared impide construir y disparar, y que un enemigo grande puede rodearla hasta llegar al jugador.
- Quedan pendientes pruebas físicas de Android, medición de FPS y consumo, animaciones direccionales completas, música, iluminación con sombras y juego LAN. Esta versión es una compilación de prueba individual.

## Prototipo 0.0.2

- El coordinador conectó el campamento, el comercio, los controles de inventario, la pausa, los efectos temporales y la economía de las diez rondas. El descanso individual espera confirmación. Los precios y recursos iniciales son provisionales.
- El subagente de catálogo implementó las defensas y el generador. El de perfil desarrolló las mutaciones y los modificadores. El de Android preparó la representación gráfica de las defensas.
- En Linux se probó el perfil anterior, la compra de una M1911 por $500, la colocación de una torreta por 45 de chatarra, el inicio de oleada y la pausa. Las pruebas simulan las bajas para comprobar las transiciones de las diez rondas. Falta medir la dificultad jugando las diez completas.
- Quedan pendientes las salas conectadas del complejo, animaciones, sonido, reanimación entre jugadores, consumibles, mejoras avanzadas de armas y LAN. La ruleta equipa automáticamente y la munición se repone entre rondas. Las mejoras de cooperación como Paramédico dependen de la futura integración de aliados.
- La ejecución 53156357463 confirmó el empaquetado Android y Linux de 0.0.1 al corregir la dependencia de platform-tools.

## Responsables y resultados de 0.0.1

- Coordinador — 00, 01A/01C, contratos y unión de la aplicación. Registro de perfil, navegación, selección, especialización, ajustes, HUD y resultados en src/screens. Escritura compartida reservada al coordinador.
- Android — 01B/01D y prototipo de presentación. Compilación y empaquetado ARM64, manifiesto, automatización y matrices de píxeles en src/presentation/art.rs.
- Perfil — 02A, 03, 10B y 11A/11B. SQLite, experiencia, especialización, lógica de habilidades y comercio.
- Catálogo — 02B a 02D, 04, 09C y arena. Validación de datos RON, aparición escalonada, combate de práctica y proyectiles ácidos. El coordinador autorizó el dibujo del ácido en screens/gameplay.rs y el módulo game/arena.rs.

## Verificación

- Compilaciones Linux y Android de depuración. La firma local es para pruebas. Quedan pendientes la instalación en un teléfono real y las mediciones de rendimiento.
- Las pruebas en tests/ cubren catálogo, perfiles, migraciones, progresión, habilidades, comercio, combate y oleadas. La práctica usa 30 pasos por segundo y hasta 25 enemigos simultáneos.
- El catálogo y los modelos incluyen el contenido previsto. El cliente de práctica utiliza una selección de armas que cambia con la oleada, una arena sin obstáculos interiores y descansos de cinco segundos.
- La experiencia es provisional. Cada 1.000 puntos se sube un nivel. Un resultado genera 20 puntos por ronda, 5 por baja, 30 por reanimación y 250 por victoria. El prototipo acredita la maestría al arma final.

## Pendiente al cierre de 0.0.1

- Terminar arte y animaciones, accesibilidad, comparación de equipo, perfiles de calidad y controles configurables. Los ajustes de audio y FPS se almacenan para su integración posterior.
- Completar el mapa, navegación, inventario, reanimación, ataques especiales y balance. Conectar compras, botín, mutaciones, potenciadores, construcción y electricidad.
- Consolidar arena y sesión autoritativa antes de añadir LAN. El contrato de sesión aún solo procesa movimiento. La opción LAN permanece desactivada.
- Audio, efectos avanzados, pruebas físicas y publicación pertenecen a hitos posteriores. No hay guardado de partidas en curso.

## Evidencia local 0.0.1

Pasaron once pruebas del núcleo, Clippy sin características gráficas y la comprobación de formato. Linux con Xvfb y Vulkan por software permitió crear perfil, navegar por el arsenal, seleccionar personaje y entrar en la arena. La pantalla inicial tras reiniciar coincidió con la del perfil guardado. En la APK se verificaron ARM64, punto de entrada nativo, alineación de 16 KiB y firma v3.
