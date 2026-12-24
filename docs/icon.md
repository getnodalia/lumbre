# Icon

<p>
  <img src="../assets/icons/lumbre.png" width="160" alt="Lumbre">
  <img src="../assets/icons/lumbre-code.png" width="160" alt="Lumbre Código">
</p>

## Concept

Every Nodalia application is represented by the face of a historical figure who stands for what the
application does, in flat geometric shapes, with one feature turned into a piece of its trade:
Bernoulli and the vortices of his wig for Vortia, Eiffel and the tower in his beard for Forja.

**The sitter is Leonardo Torres Quevedo** (1852–1936), the Spanish engineer who built
*El Ajedrecista* in 1912 — a machine that played a chess endgame on its own, against a person,
and won — and who wrote, in his 1914 *Ensayos sobre Automática*, about machines that would
decide for themselves what to do next. A machine that reasons, built to run on its own, with
no one behind it: that is the idea Lumbre is named for.

**The colour is ember.** *Lumbre* is the household fire: not a blaze, the glow that is kept going. So
the face is ember orange, half of it in shade, and his forelock is a flame.

**Lumbre Código** is the same drawing with a prompt, `›_`, on a yellow tile in the lower right
corner: recognisably the same application, at work in a terminal. The prompt reads down to 32 px;
at 16 px it is a light corner, which is still enough to tell the two apart in a task bar.

An earlier direction — an abstract geometric symbol — was sketched and set aside in favour of
the family's figures.

## Colours

| | |
| --- | --- |
| Ember (lit half, shaded half) | `#FF6A13`, `#DB4300` |
| Flame and Código tile | `#FFC93C` |
| Ember of the interface accent | `#FF6A1F` |

Lumbre's accent in the Nodalia Design Language should be derived from the ember. That is one line in `accents.json` of
`nodalia-design`, and it has **not** been made yet; until it is, the desktop app uses the
default Nodalia accent. Ember is close to Pluma's orange (`#EE5A14`), so the two accents will
look related in the interface even though the icons do not.

## Choosing another drawing

The face is the official icon. *Appearance* in the desktop app also offers Torres Quevedo's work and
the piece it was made of, and keeps the choice in Lumbre's configuration folder. The choice changes
the window and, where the system allows it, the dock and the app menu.

## Files

| File | Use |
| --- | --- |
| `assets/icons/lumbre.png`, `lumbre-code.png` | 1024 px master with the rounded shape and margin (Linux, Windows, documentation) |
| `assets/icons/lumbre-fullbleed.png`, `lumbre-code-fullbleed.png` | 1024 px square, for systems that apply their own mask |
| `assets/icons/png/<name>-{16,24,32,48,64,128,256,512}.png` | Linux icon theme sizes |
| `assets/icons/<name>.ico` | Windows (16–256 px) |
| `assets/icons/<name>.icns` | macOS |

The drawing is vector and original; no photograph or other picture is traced or copied. Its source is
`packages/app-icon` in [nodalia-design](https://github.com/getnodalia/nodalia-design), and
`tools/app-icon/apply.py` there, run for `lumbre` and for `lumbre-code`, writes every file above.
