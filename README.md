# Audeidades

Lector local de PDF y EPUB con servidor y extracción de texto en Rust. El audio se genera localmente con Piper y modelos de voz neuronales en español; no se envían los libros a servicios externos.

## Ejecutar

En Windows puedes descargar el instalador desde la sección **Releases**. El instalador incluye Piper y las voces Claude y Laura; requiere Microsoft Edge. Laura se ofrece exclusivamente para uso no comercial, conforme a la licencia declarada por su creador. Consulta `TERCEROS.md` para las fuentes y condiciones.

Para compilar el código desde el repositorio:

Instala Rust desde <https://rustup.rs/> y ejecuta:

```sh
cargo run --release
```

En Windows, se abrirá una ventana de Microsoft Edge en modo aplicación. Es necesario tener Edge instalado. El servidor usa un puerto local libre y se detiene al cerrar la ventana. En otros sistemas, abre la dirección que aparece en la consola. La primera compilación necesita conexión a Internet para descargar las dependencias. Las fuentes de la interfaz también se descargan de Google Fonts si hay conexión.

El repositorio no incluye modelos ni Piper. Para ejecutar una compilación propia, coloca la distribución de Piper Windows en `runtime/piper/` y los archivos `.onnx` y `.onnx.json` de las voces en `voices/`. El selector muestra solo los modelos presentes. Consulta sus fuentes en `installer/TERCEROS.md`.

Abre un PDF o EPUB, selecciona la voz y pulsa reproducir. Puedes hacer clic en un párrafo para saltar a él. Los nombres detectados junto a verbos como «dijo» o «preguntó» reciben automáticamente una de las voces disponibles; puedes cambiarla manualmente.

El botón «Escuchar muestra» permite probar la voz seleccionada sin abrir un libro. Las voces se generan localmente. Laura procede de [HirCoir/Piper-TTS-Laura](https://huggingface.co/HirCoir/Piper-TTS-Laura), revisión `e0c134a42e8c945cf7bfa2044cf97f8ae2ca92ae`, publicada con licencia [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/): uso no comercial con atribución. La licencia y procedencia de los datos de entrenamiento no quedan detalladas en la ficha del modelo; revísalas antes de redistribuirlo o darle otro uso.

«Laura · suave (experimental)» utiliza el mismo modelo con otra combinación de velocidad y variación (`length_scale=1.08`, `noise_scale=0.5`, `noise_w=0.6`). Compárala con «Laura · original» mediante «Escuchar muestra»: no es un modelo reentrenado y la preferencia depende de la escucha.

## Limitaciones

- La identificación de personajes es heurística, no una comprensión completa de la historia. Puede omitir personajes o equivocarse, y asigna la voz al fragmento completo que contiene la atribución, no solo al diálogo.
- La entonación y el énfasis dependen del modelo y de la puntuación. El ajuste de velocidad es general; no se garantiza una interpretación expresiva.
- El lector conserva preguntas y exclamaciones, corrige espacios alrededor de los signos y procura dividir los fragmentos en límites de oración. Piper añade una pausa entre oraciones; los fragmentos excepcionalmente largos sin punto pueden dividirse dentro de una oración.
- Los PDF escaneados sin capa de texto necesitan OCR, que no está incluido. La extracción de columnas o formatos complejos puede alterar el orden.
- No se genera ni descarga un archivo de audio. El navegador reproduce la voz en directo.
- El servidor escucha exclusivamente en `127.0.0.1`, en un puerto asignado automáticamente. Los libros se mantienen en memoria y no se guardan.
- Para generar el ejecutable, ejecuta `cargo build --release`. El resultado estará en `target/release/audeidades.exe`. La interfaz está incorporada al ejecutable, pero se necesita Microsoft Edge para mostrarla. Se crea un perfil temporal de Edge para aislar la ventana.
- Las carpetas `runtime/piper` y `voices` deben permanecer en la carpeta del proyecto, o en una carpeta que contenga el ejecutable. No basta con copiar únicamente el `.exe`. Piper y sus modelos tienen sus propias licencias; revisa sus distribuciones originales antes de redistribuirlos.
