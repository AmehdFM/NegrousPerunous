# Ruta de supervivencia a LAN

[Inventario de las 17 áreas](MECHANICS.md) · [Estado de las entregas](PROGRESS.md) · [Reglas de colaboración](AGENT_RULES.md)

La referencia de partida es 0.0.6. Esta secuencia sustituye el calendario anterior a LAN. Cada entrega reutiliza las mecánicas existentes. Las variantes de contenido se pueden incorporar más tarde si ya existe el sistema que les da soporte. Las casillas de este documento indican la aceptación de cada entrega, no el inicio del trabajo.

Coordinación controla contratos, dependencias, versiones, integración, pruebas y publicación. Antes de delegar se fija la revisión base y se asignan archivos exclusivos dentro de los directorios indicados. Cada agente se limita a su ficha. Los cambios de interfaz o modelo compartidos se acuerdan primero. Las pruebas críticas se mantienen en tests/. El juego debe seguir siendo utilizable en Android y Linux después de cada fase.

## 0.0.7 · Proyectiles y equipo rápido

- [x] Coordinación en game/arena.rs, game/world y game/gear. Usar un rayo por perdigón o bala, limitar alcance por muros, enemigos y penetración. Separar el M79 del daño instantáneo. Validar existencias, salud y protección en cada uso.
- [x] Física en game/arena/ordnance.rs y tests/ordnance.rs. Simular vuelo, altura, colisiones, rebote, temporizador, daño por distancia, cobertura y empuje. Compartir trayectoria entre previsión y lanzamiento.
- [x] Interfaz en screens. Acceso táctil y por teclado, selección sin pausa, previsualización, confirmación y cancelación. Mostrar existencias y resultado de uso.
- [x] Presentación e integraciones por coordinación. Mostrar trazadoras, sombras, granadas y explosiones. Mantener señales esenciales con efectos reducidos.
- [x] Comprobar cobertura, consumo único, caducidad, pruebas del núcleo, compilación y firma.
- [ ] Probar en pantalla táctil real antes de cerrar la validación móvil.

## 0.0.8 · Salud y habilidades

- [x] Lógica en game/abilities y game/arena. Centralizar origen del daño, duración, acumulación, inmunidad y limpieza de estados. Conectar habilidades, auras e invocaciones.
- [x] Presentación en presentation y screens. Distinguir estados por color, texto y duración. Verificar expiración y limpieza al reanimar.
- [ ] Validar legibilidad y rendimiento con estados simultáneos en Android físico.

## 0.0.9 · IA y oleadas

- [x] IA en game/arena/targeting.rs. Evaluar ruido, amenaza, estructuras accesibles y apoyo de blindados. La selección entre jugadores queda para 0.0.14.
- [x] Director en game/waves. Dificultad, eventos y oleadas especiales con límites simultáneos. Comprobar que ningún evento impide terminar la ronda.

## 0.0.10 · Construcción y entorno

- [x] Mundo en game/world y data. Separar geometría y materiales por mapa. Definir puertas, rutas desbloqueables, peligros, destrucción y explosiones encadenadas.
- [x] Construcción en game/construction. Validación previa, rotación, mejoras, desmontaje, combustible y red por zonas. Verificar costes únicos y navegación tras cambios.

## 0.0.11 · Presentación, sonido e interfaz

- [x] Arte en presentation. Animar personajes, enemigos, armas y objetos. Limitar residuos y efectos. Añadir señales de amenaza, jefes, dirección y estado.
- [x] Sonido en integrations/audio.rs e interfaz en screens. Mezcla espacial, prioridades, ambiente, alertas, tutorial y resultados. Verificar legibilidad con efectos reducidos y sin audio.

- [ ] Probar en Android físico la legibilidad, el audio y los controles multitáctiles.

## 0.0.12 · Inventario y progresión

- [ ] Economía en game/economy y catálogo en data. Equipar, comparar, soltar, transferir, reciclar y asignar botín. Conservar la ruleta como fuente de armas nuevas.
- [ ] Perfil en game/progression e integrations/persistence. Maestría, logros, historial y recompensas equilibradas. Probar migración y que un intercambio fallido no duplique objetos.

## 0.0.13 · Rendimiento móvil

- [ ] Medir tiempos de simulación, dibujo y memoria en Android durante hordas. Revisar sectores, reutilización, calidad, límite de FPS y suspensión.
- [ ] Verificar reanudación sin saltos de tiempo y comparar sesiones equivalentes antes y después. Documentar dispositivo, resolución y percentiles.

### Tamaño del APK Android ARM64

En la [versión 0.0.11](https://github.com/AmehdFM/NegrousPerunous/releases/tag/v0.0.11), el APK de desarrollo ocupó 109,67 MiB y el de `release` 70,58 MiB. La reducción fue del 35,65 % con la biblioteca nativa sin comprimir en ambos casos. El objetivo exploratorio de 25 a 50 MB queda por validar.

- [ ] Automatizar la compilación `release` en los scripts de Android y en GitHub Actions. Mantener disponible la compilación de desarrollo.
- [ ] Comparar el perfil estándar con LTO fino y completo, `codegen-units = 1` y `opt-level` en `s` y `z`. Variar un ajuste por vez sobre la misma revisión.
- [ ] Revisar dependencias y funciones opcionales de Bevy. Medir el ahorro al retirar las que el juego no usa.
- [ ] Evaluar la compresión de la biblioteca nativa y la extracción al instalar. Comparar tamaño de descarga, espacio instalado y tiempo de arranque.
- [ ] Verificar firma, alineación de 16 KiB, instalación y actualización sin pérdida del perfil. Comparar FPS y memoria en la misma horda y dispositivo antes de elegir la configuración.

## 0.0.14 · Cooperación local

- [ ] Simulación en game/session.rs y game/arena. Procesar entradas independientes de varios jugadores en un mundo común. Separar recursos individuales y compartidos.
- [ ] Integrar incapacitación, reanimación, espectador, reaparición, fuego amigo, ayudas y señales. Verificar con entradas simuladas que la derrota exige perder al equipo completo.

## 0.0.15 · Sincronización

- [ ] Contratos en game/session.rs y game/models. Identificadores estables, comandos, eventos, semillas, pasos fijos e instantáneas completas y diferenciales.
- [ ] Adaptadores en integrations. Simular retrasos, pérdidas y duplicados. Comparar reproducciones y restaurar una instantánea sin repetir premios ni acciones.

## 0.1.0 · LAN

- [ ] Red en integrations y sala en screens. Descubrimiento, conexión, anfitrión autoritativo, validación de entradas, interpolación y recuperación de desconexiones.
- [ ] Jugar entre Android y Linux con hasta cuatro participantes. Probar simultaneidad en la caja, compras, construcciones, reanimación, salida de clientes y fin de partida. Publicar evidencias y limitaciones.
