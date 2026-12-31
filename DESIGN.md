# Design

Read this before you build or change anything people see, on the website or in
`porthog ui`.

## Surfaces

- **Every control and surface has rounded corners, never sharp ones.** Buttons,
  tabs, tables, cards and fields take them from `useShape()`.
- **Curves inside curves are concentric.** The inner radius is the outer radius
  minus the gap between them. `nestedRadius()` works it out.

## Components and icons

- **Controls are [Fluid Functionalism](https://www.fluidfunctionalism.com/)
  components** from `web/src/components/ui`. Build on them before you write your
  own.
- **Icons are [Keyline](https://keylineicons.com/) icons.** Logos of other
  products are the one exception.

## Layout

- **Pages stay compact.** A visitor should understand the page without reading
  all of it.

## Interaction

- **Ports in the list are underlined on hover only**, never at rest.
- **An open row and its details are one block** in the color of a hovered row.

## Motion

- **The main button of the website is `SweepButton`.** Its icon sits on a tile
  that stretches over the button on hover, while the icon rides the edge and
  turns once. The tile, the icon and the label share one curve and one duration,
  360ms there and 280ms back. The curve and the 360ms were measured from the
  reference, so do not shorten them to a general rule.

## Copy

- **Write "your system", never "your computer".** Name one system only when the
  sentence is about that system.
