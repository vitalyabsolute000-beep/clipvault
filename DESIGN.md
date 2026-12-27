# Design direction

Written following the unslop skill by Damir Sokolovsky (@heydamir), CC BY 4.0.
Source copy kept in `docs/unslop-SKILL.md`.

- **Product.** Local clipboard history with fast search for people who copy and paste all day: developers, writers, support.
- **Character.** Calm, exact, a little warm.
- **World.** A desk drawer of paper index cards. Neutrals are warm graphite, the accent is amber taken from that world.
- **Moments.** The content itself carries the color: code, links, JSON, a color swatch, image thumbnails. Chrome stays quiet.
- **Signature.** Keyboard shortcuts drawn as small keycaps. One detail, used everywhere shortcuts appear.

## Rules applied

- 4px spacing grid, equal rows share one height and gap, icons align in one column.
- One warm neutral ramp, three text roles, one amber accent. No hue gradients, glows, gradient text or blobs.
- One line-icon set drawn inline, 16px, 1.5 stroke, color follows the text role. No emoji in the interface.
- Short labels, sentence case, no exclamation marks, no trailing periods on short strings, no invented claims or numbers.
- System typeface for the interface (Segoe UI Variable on Windows), Cascadia Mono for meta, numbers and keycaps. Weights 400 to 600.
- Nested radii: controls 8, rows 12, panel 16 (inner radius is outer minus padding).
- Motion only where it explains: panel fades and rises 4px in 120ms. No looping animation, no `transition-all`.
- Light and dark follow the OS, depth from surface steps and hairlines, not colored shadows.
