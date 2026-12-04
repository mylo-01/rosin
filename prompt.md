Crea una aplicación TUI (Terminal User Interface) en Rust usando `ratatui` y `crossterm` que funcione como un diapasón interactivo de violín.

### Requisitos funcionales:
1. **Armaduras (Key Signatures):** Soporte para las 11 tonalidades principales (desde 5 bemoles hasta 5 sostenidos: Reb, Lab, Mib, Sib, Fa, Do, Sol, Re, La, Mi, Si), mostrando tanto su nombre Mayor como su Relativa Menor y las alteraciones activas.
2. **Posiciones:** Soporte para Media posición, 1.ª, 2.ª, 3.ª, 4.ª y 5.ª posición.
   - Lógica musical: En posición N (1 a 5), el 1.er dedo se coloca N notas diatónicas arriba de cada cuerda al aire (Sol, Re, La, Mi), y los dedos 2, 3 y 4 siguen consecutivamente respetando las alteraciones de la armadura activa. En Media posición, la digitación cubre los primeros semitonos desde la cejilla.
   - Calcular la distancia exacta en semitonos (0 a 16) desde la cejilla para cada nota.
   - Detectar si una cuerda al aire está alterada por la armadura (marcarla como "evitar" o en gris tenue).
   - Detectar semitonos entre dedos consecutivos (dedos pegados) e indicarlo visualmente en el diapasón o en un panel inferior.
3. **Código de colores por dedo:**
   - Dedo 1 (Índice): Rojo (`Color::Red`)
   - Dedo 2 (Medio): Verde (`Color::Green`)
   - Dedo 3 (Anular): Amarillo (`Color::Yellow`)
   - Dedo 4 (Meñique): Azul (`Color::Blue`)
   - Cuerda al aire (0): Blanco (`Color::White`) si es válida en la tonalidad, o Gris oscuro (`Color::DarkGray`) si debe evitarse.
   - Destacar visualmente (por ejemplo, con negrita o corchetes `[Mib]`) las notas que sean tónicas según el modo seleccionado (Mayor o Menor).

### Interfaz (Layout con Ratatui):
- **Encabezado:** Título, tonalidad actual, alteraciones y posición activa.
- **Cuerpo principal:** Diapasón horizontal con las 4 cuerdas (Mi arriba, luego La, Re, Sol abajo, como se lee en tablatura/diapasón) y una regla de semitonos del 0 al 16. Cada nota pisada debe mostrar su nombre y color correspondiente al dedo.
- **Panel de leyenda / detalles:** Mostrar qué dedo corresponde a cada color y un resumen rápido de qué dedos van pegados (semitonos) en cada cuerda para la configuración actual.
- **Barra de controles (Footer):** Atajos de teclado claros.

### Controles de teclado:
- `←` / `→` (o `h` / `l`): Cambiar de armadura (bemoles/sostenidos).
- `↑` / `↓` (o `k` / `j`): Cambiar de posición (Media a 5.ª).
- `m`: Alternar resaltado de tónica entre Mayor y Relativa Menor.
- `q` o `Esc`: Salir limpiamente restaurando la terminal.

Entrega el `Cargo.toml` y el código completo en `src/main.rs` listo para compilar sin errores.