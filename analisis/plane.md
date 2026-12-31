# Plane

**Qué es:** un gestor de proyectos completo, alternativa libre a Jira o Linear: tareas, ciclos, módulos, páginas y analítica.

**Veredicto: te sirve como servicio, no como código para copiar.** Es el más maduro de los cuatro.

| Dato | Valor |
|---|---|
| Versión | `v1.5.3` (`940e27c`) |
| Licencia | **AGPL-3.0** |
| Tecnología | API en Python con Django; web en TypeScript con React |
| Edad | Creado en noviembre de 2022, con un equipo detrás |
| Para funcionar | Docker con 13 contenedores: web, API, tareas de fondo, PostgreSQL, Valkey, RabbitMQ y almacenamiento de archivos |

## Lo importante de la licencia

- Usarlo en tu PC o en tu empresa, sin cambios: sin problema.
- Conectar tu programa por su API: tu programa conserva su propia licencia.
- Copiar su código en tu programa, o modificarlo y ofrecerlo por red: tendrías que publicar ese código bajo AGPL.

Por eso la combinación propuesta lo deja aparte. Si vas a vender algo basado en esto, consúltalo con un abogado.

## Qué piezas aprovechar

| Pieza | Para qué | Dónde |
|---|---|---|
| Crear tareas por API | Admite `external_id` y `external_source`; si ya existe responde 409 con el identificador | [issue.py:518](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/views/issue.py#L518), [issue.py:535](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/views/issue.py#L535) |
| Actualizar tareas | `PATCH` por identificador | [issue.py:824](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/views/issue.py#L824) |
| Agrupar en módulos | Varias tareas en una sola llamada | [module.py:722](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/views/module.py#L722) |
| Dependencias entre tareas | Ruta `work-items/<id>/relations/` | [work_item.py](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/urls/work_item.py) |
| Acceso | Cabecera `X-Api-Key` | [api_authentication.py](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/middleware/api_authentication.py) |
| Límite | 60 llamadas por minuto, configurable | [common.py:165](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/settings/common.py#L165) |

## Riesgos

- **La telemetría viene activada** ([instance.py:35](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/license/models/instance.py#L35)) y va a `telemetry.plane.so` ([otlp_endpoints.py:19](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/utils/otlp_endpoints.py#L19)). Envía identificador y nombre de la instancia, dominio, versión y conteos ([telemetry_metrics.py](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/license/bgtasks/telemetry_metrics.py)). Se puede desactivar al crear el administrador.
- Su repo incluye una skill para asistentes de IA, `react-doctor`, que descarga instrucciones de una web externa y manda seguirlas. La retiré junto con el resto de `.claude/`.
- La configuración de ejemplo trae contraseñas y claves de relleno. Hay que cambiarlas y no exponerlo a internet.
- Tiene 100 avisos de seguridad publicados o más. Que se publiquen es buena señal, pero obliga a mantenerlo actualizado. Los 22 más recientes que revisé están corregidos en 1.5.3.
- Dependencias: 26 avisos en la web y 1 en la API. El único crítico es de `vite` 8.2.4 y afecta al servidor de desarrollo expuesto a la red. Detalle en [resumen-dependencias.txt](../seguridad/resultados/resumen-dependencias.txt).
