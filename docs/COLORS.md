# Chitta — Color Tokens

---

## Dark theme — Midnight Slate

| Swatch | Token | Value |
|--------|-------|-------|
| <span style="display:inline-block;width:18px;height:18px;background:#0F1117;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `bg` | `#0F1117` |
| <span style="display:inline-block;width:18px;height:18px;background:#1C2030;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `surface` | `#1C2030` |
| <span style="display:inline-block;width:18px;height:18px;background:#2E3555;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `elevated` | `#2E3555` |
| <span style="display:inline-block;width:18px;height:18px;background:#6C7AE0;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `accent` | `#6C7AE0` |
| <span style="display:inline-block;width:18px;height:18px;background:#A8B3FF;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `accent-soft` | `#A8B3FF` |
| <span style="display:inline-block;width:18px;height:18px;background:#E8EBFF;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `text` | `#E8EBFF` |
| <span style="display:inline-block;width:18px;height:18px;background:#8892b0;border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `muted` | `#8892b0` |
| <span style="display:inline-block;width:18px;height:18px;background:rgba(108,122,224,0.2);border-radius:3px;border:1px solid #444;vertical-align:middle"></span> | `border` | `rgba(108, 122, 224, 0.2)` |

---

## Light theme — Warm Linen

| Swatch | Token | Value |
|--------|-------|-------|
| <span style="display:inline-block;width:18px;height:18px;background:#FAF7F2;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `bg` | `#FAF7F2` |
| <span style="display:inline-block;width:18px;height:18px;background:#EDE8DF;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `surface` | `#EDE8DF` |
| <span style="display:inline-block;width:18px;height:18px;background:#ffffff;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `elevated` | `#ffffff` |
| <span style="display:inline-block;width:18px;height:18px;background:#3D6B5E;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `accent` | `#3D6B5E` |
| <span style="display:inline-block;width:18px;height:18px;background:#C9785A;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `accent-soft` | `#C9785A` |
| <span style="display:inline-block;width:18px;height:18px;background:#2B2621;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `text` | `#2B2621` |
| <span style="display:inline-block;width:18px;height:18px;background:#7a6e61;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `muted` | `#7a6e61` |

---

## Shared

| Swatch | Token | Value |
|--------|-------|-------|
| <span style="display:inline-block;width:18px;height:18px;background:#E24B4A;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `danger` | `#E24B4A` |
| <span style="display:inline-block;width:18px;height:18px;background:#3D6B5E;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `success` | `#3D6B5E` |
| <span style="display:inline-block;width:18px;height:18px;background:#a87a2e;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `attention` (light) | `#a87a2e` |
| <span style="display:inline-block;width:18px;height:18px;background:#e0b25c;border-radius:3px;border:1px solid #ccc;vertical-align:middle"></span> | `attention` (dark) | `#e0b25c` |

---

## Usage rules

Chitta avoids shame and failure signals (PRD §7.2):

- **`danger` is only for real errors** the user has to act on, such as a failed save or a helper
  that can't be reached. Never for overdue, unfinished or carried-over work.
- **`attention`** (warm ochre) marks things worth a look: a due date that has passed, a task
  carried over from yesterday, a sync conflict. Pair it with plain wording ("carried over",
  "was due Tuesday"), not with "late" or "failed".
- **No streak colours, no progress-to-goal reds.** Insights use the chart palette only.
- **Motion:** the app turns off animations and transitions when the OS asks for reduced motion
  (`prefers-reduced-motion`, in `frontend/src/app.css`). Don't use motion to carry meaning.
