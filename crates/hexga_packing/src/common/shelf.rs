use super::*;

#[derive(Clone, Debug)]
struct Segment<T> {
    x: T,
    width: T,
    used: bool,
}

/// A row: its segments cover the whole width.
#[derive(Clone, Debug)]
struct Shelf<T> {
    y: T,
    height: T,
    segments: Vec<Segment<T>>,
}
impl<T> Shelf<T> {
    fn is_free(&self) -> bool {
        self.segments.iter().all(|s| !s.used)
    }
}

/// Fills rows (shelves) from the bottom: a rectangle goes in the free spot of the shelf that is the closest to its height,
/// else a new shelf, as high as the rectangle, is opened above the others.
///
/// Simple, and good for rectangles of similar heights (glyphs, tiles...): it wastes the space above the smaller rectangles of
/// a shelf. A free shelf is given back (and merged with the free shelves next to it) when everything on it is freed.
/// Only in 2 dimensions.
#[derive(Clone, Debug)]
pub struct ShelfAllocator<T: Number = int> {
    size: Vector<T, 2>,
    shelves: Vec<Shelf<T>>,
}

impl<T: Number> ShelfAllocator<T> {
    fn place(&mut self, shelf: usize, segment: usize, size: Vector<T, 2>) -> Packed<T, 2> {
        let shelf = &mut self.shelves[shelf];
        let free = shelf.segments[segment].clone();
        let rect = Rectangle::new(Vector([free.x, shelf.y]), size);
        shelf.segments[segment] = Segment { x: free.x, width: size.0[0], used: true };
        if free.width > size.0[0] {
            shelf.segments.insert(segment + 1, Segment { x: free.x + size.0[0], width: free.width - size.0[0], used: false });
        }
        Packed { packer: 0, rect }
    }

    /// The free shelves next to each other become one, and the free ones on the top are removed.
    fn merge_free_shelves(&mut self) {
        let mut i = 0;
        while i + 1 < self.shelves.len() {
            if self.shelves[i].is_free() && self.shelves[i + 1].is_free() {
                let above = self.shelves.remove(i + 1);
                self.shelves[i].height = self.shelves[i].height + above.height;
            } else {
                i += 1;
            }
        }
        if self.shelves.last().is_some_and(Shelf::is_free) {
            self.shelves.pop();
        }
    }
}

impl<T: Number> From<Vector<T, 2>> for ShelfAllocator<T> {
    fn from(size: Vector<T, 2>) -> Self {
        Self { size, shelves: Vec::new() }
    }
}

/// An allocator of an empty rectangle: nothing fits in it.
impl<T: Number> Default for ShelfAllocator<T> {
    fn default() -> Self {
        Self::from(Vector([T::ZERO; 2]))
    }
}

impl<T: Number> GetSize<T, 2> for ShelfAllocator<T> {
    fn size(&self) -> Vector<T, 2> {
        self.size
    }
}

unsafe impl<T: Number> AllocFromLayout<Vector<T, 2>> for ShelfAllocator<T> {
    type Output = Packed<T, 2>;
    type Error = PackError;

    fn alloc_layout(&mut self, size: Vector<T, 2>) -> Result<Packed<T, 2>, PackError> {
        let (width, height) = (size.0[0], size.0[1]);
        if !(width > T::ZERO && height > T::ZERO) {
            return Err(PackError::Empty);
        }
        if width > self.size.0[0] || height > self.size.0[1] {
            return Err(PackError::TooBig);
        }
        // The shelf that is the closest to the height, then the spot that is the closest to the width.
        let mut best: Option<(usize, usize, (T, T))> = None;
        for (s, shelf) in self.shelves.iter().enumerate() {
            if shelf.height < height {
                continue;
            }
            for (g, segment) in shelf.segments.iter().enumerate() {
                if segment.used || segment.width < width {
                    continue;
                }
                let key = (shelf.height - height, segment.width - width);
                if best.is_none_or(|(_, _, best_key)| key < best_key) {
                    best = Some((s, g, key));
                }
            }
        }
        if let Some((shelf, segment, _)) = best {
            return Ok(self.place(shelf, segment, size));
        }

        let y = self.shelves.last().map_or(T::ZERO, |shelf| shelf.y + shelf.height);
        if y + height > self.size.0[1] {
            return Err(PackError::NoSpace);
        }
        self.shelves.push(Shelf { y, height, segments: vec![Segment { x: T::ZERO, width: self.size.0[0], used: false }] });
        Ok(self.place(self.shelves.len() - 1, 0, size))
    }
}

unsafe impl<T: Number> DeallocFromLayout<Vector<T, 2>, PackID<T, 2>> for ShelfAllocator<T> {
    fn dealloc_layout(&mut self, ptr: PackID<T, 2>, layout: Vector<T, 2>) -> Result<(), PackError> {
        let (x, y) = (ptr.pos.0[0], ptr.pos.0[1]);
        let Some(shelf) = self.shelves.iter_mut().find(|shelf| shelf.y == y) else { return Err(PackError::NotAllocated) };
        let Some(g) = shelf.segments.iter().position(|segment| segment.used && segment.x == x && segment.width == layout.0[0]) else { return Err(PackError::NotAllocated) };

        shelf.segments[g].used = false;
        if shelf.segments.get(g + 1).is_some_and(|next| !next.used) {
            let next = shelf.segments.remove(g + 1);
            shelf.segments[g].width = shelf.segments[g].width + next.width;
        }
        if g > 0 && !shelf.segments[g - 1].used {
            let freed = shelf.segments.remove(g);
            shelf.segments[g - 1].width = shelf.segments[g - 1].width + freed.width;
        }
        if shelf.is_free() {
            self.merge_free_shelves();
        }
        Ok(())
    }

    fn realloc_layout(&mut self, ptr: PackID<T, 2>, old_layout: Vector<T, 2>, new_layout: Vector<T, 2>) -> Result<Packed<T, 2>, PackError> {
        realloc_by_moving(self, ptr, old_layout, new_layout)
    }
}
