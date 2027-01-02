# NegrousPerunous · Mecánicas antes de LAN y ampliaciones futuras

[Plan maestro](MASTER_PLAN.md) · [Estado de las entregas](PROGRESS.md) · [Diseño](../diseno.html)

Esta lista parte de la versión 0.0.6 e incluye los avances hasta la 0.0.11. El coordinador las actualiza tras revisar la implementación y las pruebas. Una definición en el catálogo por sí sola no demuestra que una mecánica esté disponible en partida.

- **[x]** Implementada en el prototipo. Puede necesitar balance o validación física.
- **[ ] Parcial** Hay una parte funcional o un contrato que falta integrar.
- **[ ]** Pendiente.
- **Base** Agrupa las reglas y los contratos que se deben estabilizar antes de la primera sesión LAN.
- **Ampliación** Conserva las variantes y el contenido que se pueden añadir después de estabilizar su sistema base. La versión indicada identifica el sistema al que pertenecen. Estas tareas pueden continuar después de la 0.1.0.

La primera partida en red de la **0.1.0** debe reutilizar los sistemas locales. Cada mecánica nueva define quién puede activarla, con qué recursos, qué entidades modifica y qué datos necesita la presentación. Antes de crear un sistema adicional se comprueba si el comportamiento cabe en uno existente.

## 01 · Movimiento y controles

### Base · 0.0.8, 0.0.11 y 0.0.13

- [x] Movimiento libre en 360°.
- [x] Apuntado independiente del desplazamiento.
- [x] Joysticks dinámicos y configurables.
- [x] Cámara de seguimiento.
- [x] Colisiones con el escenario y las estructuras.
- [ ] Parcial · Velocidad según arma, personaje y efectos.
- [x] Ralentización y empuje con resolución de colisiones.

### Ampliación · 0.0.8 y 0.0.11

- [x] Sprint con consumo y recuperación de resistencia.
- [x] Esquive o desplazamiento rápido de uso general.
- [x] Animaciones de movimiento según la dirección.

## 02 · Sistema de armas

### Base · 0.0.7 y 0.0.12

- [x] Armas convencionales.
- [x] Armas cuerpo a cuerpo.
- [x] Retroceso y dispersión.
- [x] Recarga y munición limitada.
- [x] Cambio de armas.
- [x] Rarezas y modificadores.
- [x] Mejoras por niveles.
- [ ] Parcial · Modos automático, semiautomático y por ráfaga.
- [ ] Parcial · Penetración de enemigos.
- [ ] Soltar, recoger e intercambiar armas conservando munición, nivel y modificadores.

### Ampliación · 0.0.7, 0.0.11 y 0.0.12

- [ ] Recarga individual por cartucho e interrupción de la secuencia.
- [ ] Accesorios y modificaciones físicas.
- [x] Arma equipada visible en manos del personaje.
- [ ] Inspección de estadísticas del arma.

## 03 · Proyectiles y física

### Base · 0.0.7 y 0.0.10

- [x] Balas y perdigones con trazadoras visibles hasta el impacto.
- [x] Colisiones de disparos con obstáculos.
- [x] Proyectiles físicos con velocidad, trayectoria, alcance, tiempo de vida y detección de impactos a lo largo del recorrido.
- [x] Explosiones con daño decreciente según la distancia.
- [x] Empuje por explosiones.
- [x] Bloqueo de explosiones por muros.
- [x] Cobertura de cajas y barriles destructibles.
- [x] Objetos destructibles del escenario con estado de destrucción compartible.

### Ampliación · 0.0.7, 0.0.10 y 0.0.11

- [ ] Penetración según arma y material.
- [ ] Rebotes y desvíos según el impacto.
- [x] Marcas de bala y chispas en metal.
- [x] Objetos explosivos que puedan provocar detonaciones en cadena.
- [ ] Cohetes con estela y explosión por contacto.
- [ ] Variantes eléctricas, incendiarias, congelantes y explosivas sobre el mismo sistema de proyectiles.

Mantener impacto instantáneo para las armas convencionales y simular el vuelo de los arrojadizos y armas especiales. El ácido enemigo sirve de referencia para trayectorias visibles y zonas persistentes. La simulación resuelve el daño aunque se reduzcan las partículas.

## 04 · Arrojadizos y consumibles

### Base · 0.0.7

- [x] Equipamiento rápido con selección, uso y consumo de existencias.
- [x] Indicador de trayectoria que utilice las mismas reglas de vuelo y colisión que el lanzamiento.
- [x] Granada de fragmentación con trayectoria parabólica, rebote, temporizador y explosión.
- [x] Botiquín con límite de salud y consumo validado.

### Ampliación · 0.0.7, 0.0.8 y 0.0.9

- [ ] Granada incendiaria.
- [ ] Granada de humo.
- [ ] Granada de aturdimiento.
- [ ] Molotov que se rompa al impactar y deje fuego persistente.
- [ ] Minas de proximidad.
- [ ] C4 con detonación remota.
- [ ] Cuchillos arrojadizos con recuperación opcional.
- [ ] Señuelo del catálogo que atraiga zombis antes de explotar.
- [ ] Inyecciones de adrenalina.
- [x] Placas de armadura.
- [ ] Chaleco del catálogo.
- [ ] Caja de munición para el equipo.

## 05 · Salud, daño y estados

### Base · 0.0.8

- [x] Salud y armadura.
- [x] Daño crítico.
- [x] Curación y regeneración.
- [x] Invulnerabilidad temporal.
- [x] Resistencias y reducción de daño.
- [x] Daño periódico con origen, intervalo y duración.
- [x] Acumulación, renovación y combinación de efectos.
- [x] Inmunidades específicas de cada tipo de entidad.
- [x] Ralentización.
- [x] Aturdimiento.

### Ampliación · 0.0.8

- [x] Sangrado.
- [x] Quemaduras.
- [x] Envenenamiento.
- [x] Congelación.
- [x] Electrocución.

## 06 · Personajes y habilidades

### Base · 0.0.8 y 0.0.14

- [x] Seis personajes predeterminados.
- [x] Habilidades pasivas, activas y definitivas.
- [x] Enfriamientos y carga de habilidades.
- [x] Progresión permanente.
- [x] Árboles de habilidades.
- [ ] Parcial · Habilidades que afectan a aliados, con validación del objetivo y el alcance.
- [x] Invocaciones y entidades controladas con propietario y ciclo de vida.

### Ampliación · 0.0.8 y 0.0.11

- [ ] Parcial · Efectos visuales específicos de cada habilidad.
- [x] Aura de perjuicio del Científico.
- [ ] Auras de beneficio para aliados.
- [ ] Sinergias entre personajes.
- [x] Animaciones específicas de habilidades.

## 07 · Enemigos e inteligencia artificial

### Base · 0.0.9 y 0.0.14

- [x] Aparición progresiva.
- [x] Aumento de estadísticas por oleada.
- [x] Navegación entre sectores.
- [x] Flanqueo.
- [x] Enemigos élite.
- [x] Ataques especiales con aviso previo.
- [x] Jefes con fases.
- [x] Destrucción de defensas.
- [ ] Parcial · Selección entre superviviente y estructuras lista. Falta elegir entre compañeros en LAN.
- [x] Agresividad con reglas de adquisición, pérdida y cambio de objetivo.
- [x] Enemigos que prioricen estructuras.

### Ampliación · 0.0.9 y 0.0.11

- [x] Atracción por ruido y disparos.
- [x] Enemigos que apoyen a otros enemigos.
- [x] Animaciones de aparición, ataque y muerte.
- [ ] Variaciones individuales de comportamiento.

## 08 · Oleadas y dificultad

### Base · 0.0.9 y 0.0.14

- [x] Oleadas infinitas.
- [x] Temporizador sin pausas obligatorias.
- [x] Jefes cada cinco oleadas.
- [x] Mutaciones cada tres oleadas.
- [x] Límite de enemigos simultáneos.
- [ ] Parcial · Dificultad según el número de jugadores.
- [x] Selector de dificultad.
- [x] Modificadores de partida acordados al iniciar.
- [x] Reglas de inicio, duración y fin de eventos de oleada.

### Ampliación · 0.0.9

- [x] Oleadas especiales.
- [x] Eventos aleatorios.
- [x] Director de hordas adaptable.
- [x] Recompensas especiales por desafíos.

## 09 · Economía y botín

### Base · 0.0.12 y 0.0.14

- [x] Dinero individual.
- [x] Chatarra.
- [x] Ruleta itinerante como única fuente de armas nuevas tras el equipo inicial.
- [x] Estaciones de mejora de armas.
- [x] Máquinas de mejoras personales durante la partida.
- [x] Compra de munición y armadura.
- [x] Botín de enemigos, incluida munición.
- [x] Potenciadores temporales.
- [ ] Parcial · Inventario y límites de capacidad.
- [ ] Transferencia de dinero.
- [ ] Intercambio de objetos.
- [ ] Recompensas por asistencias.
- [ ] Propiedad temporal del botín y resolución de recogidas simultáneas.
- [ ] Contador y ubicación de ruleta compartidos por todo el equipo.

### Ampliación · 0.0.12

- [ ] Reciclaje de armas.
- [ ] Venta de equipamiento.
- [x] Cofres de recursos.
- [ ] Botín con rarezas.

## 10 · Construcción y defensas

### Base · 0.0.10

- [x] Construcción durante el combate.
- [x] Posicionamiento libre en terreno válido.
- [x] Barricadas.
- [x] Torretas.
- [x] Trampas eléctricas.
- [x] Reflectores.
- [x] Generador.
- [x] Reparación de estructuras.
- [x] Mejoras individuales de estructuras.
- [x] Desmontaje y recuperación de materiales.
- [x] Rotación de estructuras.
- [x] Vista previa que distinga posiciones válidas e inválidas.
- [x] Red eléctrica por zonas.

### Ampliación · 0.0.10

- [x] Puertas reforzadas.
- [x] Estaciones médicas.
- [x] Trampas mecánicas.
- [x] Consumo y reposición de combustible.

## 11 · Mapas y entorno

### Base · 0.0.10

- [x] Mapa dividido en sectores.
- [x] Exploración y recompensas.
- [x] Minimapa.
- [x] Indicador de ruleta.
- [x] Renderizado de sectores visibles.
- [x] Iluminación dinámica.
- [x] Puertas desbloqueables.
- [x] Zonas comprables.
- [x] Obstáculos destructibles con actualización de rutas y colisiones.
- [x] Superficies con propiedades físicas.
- [x] Geometría y objetos del complejo definidos en un archivo de mapa.

### Ampliación · 0.0.10

- [x] Barriles explosivos.
- [x] Trampas propias del escenario.
- [x] Zonas ambientales peligrosas.
- [x] Eventos ambientales.
- [x] Secretos y habitaciones ocultas.

## 12 · Arte y efectos visuales

### Base · 0.0.7 y 0.0.11

- [x] Estilo pixel art sombrío.
- [x] Partículas de impacto.
- [x] Casquillos y humo.
- [x] Efectos de iluminación.
- [x] Números de daño.
- [x] Animaciones de recarga.
- [x] Sprites de proyectiles y arrojadizos con rotación y sombra cuando corresponda.
- [x] Efectos de estados alterados que permitan identificar sus consecuencias.

### Ampliación · 0.0.11

- [x] Animaciones de personajes al caminar, atacar, recargar y usar habilidades.
- [x] Animaciones de enemigos al aparecer, caminar, atacar y morir.
- [x] Sprites individuales de armas.
- [x] Sprites de objetos y equipamiento.
- [x] Sangre persistente con límites de cantidad y duración.
- [x] Cadáveres temporales.
- [x] Efectos visuales de rareza.
- [x] Sacudida de cámara desactivable con efectos reducidos.
- [x] Transiciones de muerte y aparición.

## 13 · Sonido

### Base · 0.0.11 y 0.0.13

- [x] Sonidos diferenciados por familia de armas.
- [x] Sonidos básicos de interfaz y combate.
- [x] Sonidos de habilidades.
- [x] Audio espacial estéreo.
- [x] Sonidos de enemigos según distancia.
- [x] Sonidos de proyectiles y explosiones.
- [x] Alertas sonoras de jefe y oleada.
- [x] Prioridad y límite de sonidos simultáneos.

### Ampliación · 0.0.11

- [x] Sonidos de pasos.
- [x] Sonidos según superficie.
- [x] Ambiente sonoro de cada escenario.
- [x] Música original dinámica según la intensidad.

## 14 · Interfaz y experiencia de usuario

### Base · 0.0.11, 0.0.12 y 0.0.14

- [x] Menú principal.
- [x] Perfil y estadísticas.
- [x] Configuración persistente.
- [x] Contador de FPS.
- [x] HUD de combate.
- [ ] Parcial · Personalización de controles.
- [ ] Inventario interactivo.
- [ ] Comparación de armas.
- [x] Indicadores de dirección del daño recibido.
- [x] Indicadores de enemigos fuera de pantalla.
- [x] Indicadores de estados alterados.
- [x] Barra de vida de los jefes.
- [x] Pantalla de resultados detallada.

### Ampliación · 0.0.11 y 0.0.12

- [x] Registro de las cuatro bajas más recientes en el resumen.
- [x] Tutorial básico.
- [ ] Notificaciones de desbloqueos.

## 15 · Progresión y contenido permanente

### Base · 0.0.12

- [x] Perfil SQLite.
- [x] Estadísticas de partidas.
- [x] Experiencia de personajes.
- [x] Desbloqueo de habilidades.
- [ ] Parcial · Logros.
- [ ] Parcial · Maestría de armas.
- [ ] Historial detallado de partidas.
- [ ] Registrar cada resultado una sola vez y mantener separados el inventario temporal y el perfil permanente.

### Ampliación · 0.0.12

- [ ] Recompensas por niveles.
- [ ] Desafíos permanentes.
- [ ] Mejoras cosméticas.
- [ ] Desbloqueo progresivo de contenido.

Evitar ventajas permanentes que impidan equilibrar un equipo de jugadores nuevos y veteranos.

## 16 · Cooperación previa a LAN

### Base · 0.0.14

- [ ] Simular simultáneamente a varios jugadores sin conexión de red.
- [ ] Asignar un identificador único a cada entidad.
- [ ] Separar al jugador local de los jugadores remotos.
- [ ] Mantener un estado individual por jugador.
- [ ] Seleccionar entre varios jugadores como objetivo de cada enemigo.
- [ ] Reanimar a compañeros caídos.
- [ ] Incorporar un estado de incapacitación previo a la muerte.
- [ ] Limitar el tiempo disponible para reanimar.
- [ ] Resolver muerte definitiva y modo espectador.
- [ ] Reaparecer al comienzo de otra oleada cuando el modo lo permita.
- [ ] Configurar fuego amigo, incluidos disparos, explosiones y zonas persistentes.
- [ ] Resolver colisiones entre jugadores.
- [ ] Transferir recursos.
- [ ] Combinar dinero individual y chatarra compartida.
- [ ] Aplicar potenciadores compartidos.
- [ ] Atribuir asistencias.
- [ ] Escalar la dificultad cooperativa.
- [ ] Finalizar la partida cuando muera todo el equipo.
- [ ] Mostrar la posición de compañeros.
- [ ] Señalar enemigos u objetos mediante un ping.

Comprobar localmente con dos a cuatro participantes que la caída de uno no termine la partida de los demás. Repetir compras, recogidas y reanimaciones simultáneas y comprobar que cada efecto se resuelva una sola vez.

## 17 · Arquitectura y rendimiento

### Base · 0.0.13 a 0.0.15

- [x] Separación de lógica, integraciones y pantallas.
- [x] Pruebas independientes en `tests/`.
- [ ] Parcial · Procesamiento por sectores.
- [ ] Parcial · Reutilización de entidades y proyectiles.
- [ ] Parcial · Configuración de calidad gráfica.
- [ ] Identificadores estables para entidades durante toda su vida.
- [ ] Simulación determinista con secuencias de comandos reproducibles.
- [ ] Separar la simulación de la representación visual.
- [ ] Sistema centralizado de eventos.
- [ ] Comandos de jugador independientes del dispositivo.
- [ ] Generación aleatoria controlada mediante semillas.
- [ ] Serialización del estado de partida para sincronización.
- [ ] Instantáneas completas y parciales.
- [ ] Interpolación de movimiento.
- [ ] Límite configurable de FPS.
- [ ] Medición de rendimiento por sistema.
- [ ] Gestión de memoria y reutilización de recursos.
- [ ] Recuperación al suspender y reanudar Android.

## Comprobación final · 0.1.0

- [ ] Comprobar que los mismos comandos y semillas producen el mismo estado en la simulación local. Comparar instantáneas en puntos críticos.
- [ ] Verificar que cambiar calidad, FPS o efectos visuales no altera el daño, las colisiones, las recompensas ni la duración de las oleadas.
- [ ] Medir rendimiento y consumo de memoria en Android físico. Probar una horda completa con partículas, explosiones, estructuras y cambios de sector.
- [ ] Conectar Android y Linux por LAN con un anfitrión que valide las acciones del equipo. Confirmar que compras, bajas, botín y resultados coincidan en todos los dispositivos.
