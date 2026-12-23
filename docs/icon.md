# Icon

<p>
  <img src="../assets/icons/lumbre.png" width="160" alt="Lumbre">
  <img src="../assets/icons/lumbre-code.png" width="160" alt="Lumbre Código">
</p>

## Concept

Every Nodalia application is represented by a historical figure who stands for what the application
does, drawn by Nodalia in four flat tones over something of their trade: Bernoulli and his
streamlines for Vortia, Eiffel and his lattice for Forja. Lumbre follows the family.

**The sitter is Leonardo Torres Quevedo** (1852–1936), the Spanish engineer who built
*El Ajedrecista* in 1912 — a machine that played a chess endgame on its own, against a person,
and won — and who wrote, in his 1914 *Ensayos sobre Automática*, about machines that would
decide for themselves what to do next. A machine that reasons, built to run on its own, with
no one behind it: that is the idea Lumbre is named for.

**The colour is ember.** *Lumbre* is the household fire: not a blaze, the glow that is kept going. So
the sitter stands before rings of light, from ember orange to a warm yellow at the centre, and his
dark suit reads against them at any size.

**Lumbre Código** is the same drawing with a prompt, `›_`, on a light tile in the lower right
corner: recognisably the same application, at work in a terminal. The tile stays legible down to
32 px; at 16 px it reads as a light corner, which is still enough to tell the two apart in a task
bar.

An earlier direction — an abstract geometric symbol — was sketched and set aside in favour of
the family's portraits.

## Colours

| | |
| --- | --- |
| Ember (field) | `#F07A24` |
| Light (centre of the glow, Código tile) | `#FFD27A` |
| Ember of the interface accent | `#FF6A1F` |

Lumbre's accent in the Nodalia Design Language should be derived from the ember. That is one line in `accents.json` of
`nodalia-design`, and it has **not** been made yet; until it is, the desktop app uses the
default Nodalia accent. Ember is close to Pluma's orange (`#EE5A14`), so the two accents will
look related in the interface even though the icons do not.

## Files

| File | Use |
| --- | --- |
| `assets/icons/lumbre.png`, `lumbre-code.png` | 1024 px master with the rounded shape and margin (Linux, Windows, documentation) |
| `assets/icons/lumbre-fullbleed.png`, `lumbre-code-fullbleed.png` | 1024 px square, for systems that apply their own mask |
| `assets/icons/png/<name>-{16,24,32,48,64,128,256,512}.png` | Linux icon theme sizes |
| `assets/icons/<name>.ico` | Windows (16–256 px) |
| `assets/icons/<name>.icns` | macOS |
| `design/icon/` | The source photograph and its licence |

The drawing is vector. Its editable source is `tools/app-icon` in
[nodalia-design](https://github.com/getnodalia/nodalia-design): the tone planes traced from the
photograph, the palette, the glow and the Código mark. `apply.py lumbre` and `apply.py lumbre-code`
there write every file above.

Provenance and licence of the photograph: [`design/icon/SOURCE.md`](../design/icon/SOURCE.md).

## Not done

- The Linux `.desktop` entry and icon-theme installation come with packaging.
- The macOS bundle and the Windows executable resource, likewise.
- The icon has been reviewed at 16–400 px on light and dark backgrounds, not yet in a real
  launcher or dock.
