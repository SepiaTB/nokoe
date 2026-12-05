# Estética: tomar como referencia Handy

Análisis para decidir (5 de diciembre de 2026). El usuario quiere una app más bonita, y pone como referencia Handy, que es sencilla, funcional y bonita. Comparación con las capturas que pasó de Handy 0.10.2 y con las del README.

## Qué hace bien Handy

- **Barra lateral** con icono y nombre de cada sección (General, Historial, Modelos, Avanzado, Acerca de), y la activa resaltada con el color de la marca.
- **Ajustes en filas.** Cada ajuste es una fila con su nombre, un icono ⓘ con la explicación al pasar el ratón y el control a la derecha. Las filas se agrupan en tarjetas bajo un título pequeño en mayúsculas (GENERAL, IDIOMAS, SONIDO).
- **Poco texto a la vista.** Las explicaciones largas van en el ⓘ, no debajo de cada campo.
- **Acciones con iconos** en cada elemento del historial (copiar, favorito, repetir, borrar), en lugar de una fila de botones.
- **Un solo color de acento** para la sección activa, los interruptores y el botón principal.
- **Barra inferior fija** con el modelo activo, que se puede cambiar desde ahí, y la versión con «Buscar actualizaciones».
- **Modelos** en una tabla con una nota por idioma, la velocidad en barras, el tamaño y etiquetas («Recomendado», «Más preciso»). Es justo lo que decidimos copiar en D40.
- **«Transcribir archivo»** encima del historial, que es nuestro «Importar audio» (D39).

## Cómo está ahora meeting-notes

- Ventana estrecha (520 × 720) con tres pestañas arriba: Grabación, Reuniones y Ajustes.
- **Detalle de una reunión:** seis botones en dos filas (plantilla, Regenerar notas, Copiar notas, Exportar, Abrir carpeta, Borrar) y debajo otras tres pestañas (Notas, Transcripción, Preguntar). Se ve recargado.
- **Ajustes:** una sola página larga, con explicaciones debajo de cada campo.
- Azul del sistema como acento, sin identidad propia.
- Pie con la versión y los atajos.

## Propuesta

1. **Ventana con barra lateral**, algo más ancha (unos 760 × 600), con estas secciones:
   - **Grabación:** botón grande, niveles y la transcripción en vivo.
   - **Reuniones:** historial con búsqueda e «Importar audio».
   - **Modelos:** como en Handy (D40).
   - **Ajustes:** General, Notas con IA y Datos.
   - **Acerca de:** versión, carpetas de datos y de logs, y créditos.

   Con la ventana estrecha, la barra se queda solo en iconos.
2. **Ajustes en filas** con ⓘ, agrupados en tarjetas con títulos en mayúsculas, como Handy.
3. **Detalle de la reunión más limpio:**
   - un botón principal, «Regenerar notas»;
   - el resto como iconos en la cabecera (copiar, exportar, carpeta, borrar);
   - la plantilla, como un selector pequeño junto al título.
4. **Un color de acento propio**, sacado del icono, y modo oscuro cuidado.
5. **Barra inferior** con el modelo activo y la versión, y ahí el aviso de actualización (ver [13-actualizaciones-y-descargas.md](13-actualizaciones-y-descargas.md)).
6. De paso, como en Handy: **«Abrir al iniciar sesión»** en Ajustes → General.

**Cómo hacerlo:** primero una maqueta navegable con el núcleo simulado (`npm run dev`) para verla y ajustarla. Después se pasa a la app, pantalla por pantalla, con los tests de componentes y las capturas del README al día.

**Para decidir:**
- ¿Ventana con barra lateral o seguimos con la estrecha y solo pulimos el estilo?
- ¿Cuándo, respecto a la hoja de ruta?

**Decidido (5 de diciembre, D46):** ventana con barra lateral, después de la 0.7.0, empezando por una maqueta.
