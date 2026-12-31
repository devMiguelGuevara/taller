# open-ui (`21ar/open-ui`)

Revisado el 28-12-2026 en el commit `9cb21bdeb84792eefdb07a08a99145890113c048`, **solo en remoto**. No se ha descargado al proyecto ni se ha ejecutado nada.

## Qué es

Una biblioteca de grabaciones y capturas de interfaces reales: más de 500 aplicaciones, casi todas de móvil, con una guía de texto por ejemplo. No es una librería de componentes: no trae botones, tablas ni ventanas listas para usar.

| Dato | Valor |
|---|---|
| Tamaño | Unos 5,3 GB en 16.949 archivos (2.475 vídeos y 3.475 imágenes) |
| Licencia | **Ninguna** |
| Antigüedad | Creado el 21-12-2026; es el único repositorio público de su autor |
| Código | 4 programas de Python y 2 de JavaScript, para generar y mostrar el catálogo |

## Decisión: mirar ideas, no copiar

- **Sin licencia no hay permiso para reutilizar nada.** Además, las capturas son de productos de otras empresas. No se copian imágenes, vídeos, iconos, textos ni código.
- **No se clona.** Son 5,3 GB y basta con abrir el ejemplo concreto en su [galería](https://openui.lol/) o en [GitHub](https://github.com/21ar/open-ui).
- **Seguridad:** en los nombres de archivo no hay ejecutables ni librerías compiladas. Hay un hook de Git (`.githooks/pre-commit`) que ejecuta `tools/build.py`; leí el hook, no los programas de Python.
- **`AI.md` da instrucciones a asistentes de IA.** Las leí y son consejos de diseño, sin órdenes de descarga ni de envío de datos. Aun así, las trato como información y no como órdenes.

## Qué ayuda a una herramienta de archivos

Hay muy poco sobre archivos: la etiqueta «Folder» tiene 2 ejemplos y no hay etiquetas de tabla, lista ni barra lateral. Lo aprovechable son los estados de la interfaz:

| Etiqueta | Ejemplos | Dónde encajaría |
|---|---|---|
| Progress | 349 | Avance al comparar o leer carpetas grandes |
| Success State | 283 | Resumen final |
| Loading | 218 | Espera mientras se abre un archivo comprimido |
| Tabs | 130 | Cambiar entre comparar, organizar y listar |
| Theme | 114 | Tema claro y oscuro |
| Empty State | 70 | «Las carpetas son iguales», «ninguna regla se aplica» |
| Delete | 30 | Confirmar antes de mandar algo a la papelera |
| Error State | 24 | Archivo dañado o con contraseña |

## Ideas que se pueden aplicar

- Diseñar cada estado por separado: en reposo, trabajando, vacío, con error y terminado.
- Mantener fijo un punto de referencia, como las dos carpetas comparadas, mientras cambia el resto.
- Separar lo que se está previsualizando de lo que ya está confirmado. Encaja con la simulación de `organizar`.
- Ofrecer siempre teclado además de gestos, comprobar el contraste y respetar la opción de reducir animaciones.
- Probar con nombres largos, respuestas lentas e interrupciones.

## Cuándo se usaría

`archivador` es de línea de comandos y no tiene ventanas. En esta versión solo se aplica la parte de estados y jerarquía a los textos de la terminal. El resto queda para una interfaz gráfica, que iría en su propio plan. Para una de escritorio, `rscode` es mejor referencia técnica, porque está hecho para ventanas y teclado.
