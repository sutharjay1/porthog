export interface Box {
  left: number
  top: number
  width: number
  height: number
}

/** Space between two blocks. */
const GAP = 6
/** Every block has room for its port and a finger. With the gap. */
const NARROWEST = 72
const LOWEST = 60
const SMALLEST = 5400
/** Enough for the largest block to stand out. */
const SHORTEST = 384

/** The height that leaves at least half of the space to the real sizes. */
export function heightFor(blocks: number, width: number) {
  return Math.max(SHORTEST, Math.ceil((blocks * SMALLEST * 2) / width))
}

/** A box for each size, with the area as its share. Takes the largest first.
 *  A block that would be too small to use is made larger, and the others give
 *  up a little for it. */
export function layOut(sizes: number[], width: number, height: number): Box[] {
  // The gap after the last block falls outside.
  const space = { left: 0, top: 0, width: width + GAP, height: height + GAP }
  let areas = shareOut(sizes, space.width * space.height, SMALLEST)
  const boxes: Box[] = []
  while (areas.length > 0) {
    // A strip fills the short side, and the next one goes beside it.
    const wide = space.width >= space.height
    const [side, room] = wide
      ? [space.height, space.width]
      : [space.width, space.height]
    const [shortest, thinnest] = wide
      ? [LOWEST, NARROWEST]
      : [NARROWEST, LOWEST]
    const most = Math.max(Math.floor(side / shortest), 1)
    /** The depth that the blocks after the first `count` need. */
    const needed = (count: number) =>
      Math.ceil((areas.length - count) / most) * thinnest

    let count = 1
    // Another block joins as long as that makes the strip more square, or
    // when the others would not fit without it.
    while (
      count < Math.min(areas.length, most) &&
      (needed(count) + thinnest > room ||
        worst(areas.slice(0, count + 1), side) <=
          worst(areas.slice(0, count), side))
    )
      count++

    const strip = areas.slice(0, count)
    const rest = areas.slice(count)
    const depth = rest.length
      ? Math.max(Math.min(sum(strip) / side, room - needed(count)), thinnest)
      : room
    let { left, top } = space
    for (const length of shareOut(strip, side, shortest)) {
      const [width, height] = wide ? [depth, length] : [length, depth]
      boxes.push({ left, top, width: width - GAP, height: height - GAP })
      if (wide) top += length
      else left += length
    }
    if (wide) {
      space.left += depth
      space.width -= depth
    } else {
      space.top += depth
      space.height -= depth
    }
    areas = shareOut(rest, space.width * space.height, 0)
  }
  return boxes
}

/** Splits `space` by size, with at least `smallest` for each. The sizes go
 *  from large to small. */
function shareOut(sizes: number[], space: number, smallest: number) {
  const least = Math.min(smallest, space / sizes.length)
  let left = space
  let total = sum(sizes)
  // From the smallest up, because each one that is raised shrinks the rest.
  let raised = sizes.length
  while (raised > 0 && !((sizes[raised - 1] / total) * left >= least)) {
    raised--
    left -= least
    total -= sizes[raised]
  }
  // Nothing to compare, such as CPU when every process waits.
  if (raised === 0) return sizes.map(() => space / sizes.length)
  return sizes.map((size, index) =>
    index < raised ? (size / total) * left : least
  )
}

function sum(numbers: number[]) {
  return numbers.reduce((total, number) => total + number, 0)
}

/** How far the least square block in a strip is from a square. */
function worst(areas: number[], side: number) {
  const depth = sum(areas) / side
  return Math.max(
    ...areas.map((area) => {
      const length = area / depth
      return Math.max(length / depth, depth / length)
    })
  )
}
