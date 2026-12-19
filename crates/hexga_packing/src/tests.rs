use super::*;

fn overlap<T: Number, const N: usize>(a: &Rectangle<Vector<T, N>>, b: &Rectangle<Vector<T, N>>) -> bool {
    (0..N).all(|i| a.pos.0[i] < b.pos.0[i] + b.size.0[i] && b.pos.0[i] < a.pos.0[i] + a.size.0[i])
}
fn inside<T: Number, const N: usize>(r: &Rectangle<Vector<T, N>>, size: Vector<T, N>) -> bool {
    (0..N).all(|i| r.pos.0[i] >= T::ZERO && r.pos.0[i] + r.size.0[i] <= size.0[i])
}

/// Gives back what [`AllocFromLayout::alloc_layout`] gave.
fn free<T: Number, const N: usize, A: RectAllocator<T, N>>(allocator: &mut A, packed: Packed<T, N>) -> Result<(), PackError> {
    allocator.dealloc_layout(packed.id(), packed.rect.size)
}

/// Nothing is allocated, as far as a [`RectAllocator`] can tell: the whole rectangle can be allocated, in the first packer.
fn is_empty<T: Number, const N: usize, A: RectAllocator<T, N>>(allocator: &mut A) -> bool {
    let size = allocator.size();
    let Ok(whole) = allocator.alloc_layout(size) else { return false };
    free(allocator, whole).unwrap();
    whole.packer == 0
}

/// A deterministic mix of allocations and deallocations: the rectangles never overlap nor move, whatever the policy.
fn stress<const N: usize, A: RectAllocator<int, N>>(make: impl Fn(Vector<int, N>) -> A, page: int, max_side: int) {
    let mut a = make(Vector([page; N]));
    let mut live: Vec<Packed<int, N>> = Vec::new();
    let mut seed = 12345u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as int
    };
    for step in 0..3000 {
        if step % 3 == 2 && !live.is_empty() {
            let packed = live.swap_remove(next() as usize % live.len());
            free(&mut a, packed).unwrap();
        } else if let Ok(got) = a.alloc_layout(Vector(core::array::from_fn(|_| 1 + next() % max_side))) {
            live.push(got);
        }
        if step % 50 != 0 {
            continue;
        }
        for (i, packed) in live.iter().enumerate() {
            assert!(inside(&packed.rect, a.size()));
            for other in &live[i + 1..] {
                assert!(packed.packer != other.packer || !overlap(&packed.rect, &other.rect), "{packed:?} overlaps {other:?}");
            }
        }
    }
    for packed in live {
        free(&mut a, packed).unwrap();
    }
    // Everything is free: the whole rectangle is available again.
    assert!(a.alloc_layout(Vector([page; N])).is_ok());
}

/// What every 2d [`RectAllocator`] must keep, whatever its policy.
fn contract<A: RectAllocator>(make: impl Fn(Vec2i) -> A) {
    // Refuses what can't be allocated.
    let mut a = make(vec2i(8, 8));
    assert!(a.alloc_layout(vec2i(0, 3)).is_err());
    assert!(a.alloc_layout(vec2i(3, -1)).is_err());
    assert!(a.alloc_layout(vec2i(9, 1)).is_err());
    assert!(a.alloc_layout(vec2i(1, 9)).is_err());
    assert!(is_empty(&mut a));
    assert_eq!(a.size(), vec2i(8, 8));

    // The whole rectangle can be used, and is given back.
    let whole = a.alloc_layout(vec2i(8, 8)).unwrap();
    assert_eq!(whole.rect, Rect2i::new(Vec2i::ZERO, vec2i(8, 8)));
    free(&mut a, whole).unwrap();
    assert!(is_empty(&mut a));

    // Giving back twice, or something unknown, fails.
    let first = a.alloc_layout(vec2i(4, 4)).unwrap();
    let second = a.alloc_layout(vec2i(4, 4)).unwrap();
    free(&mut a, first).unwrap();
    assert_eq!(free(&mut a, first), Err(PackError::NotAllocated));
    assert_eq!(a.dealloc_layout(PackID { packer: 0, pos: vec2i(7, 7) }, vec2i(1, 1)), Err(PackError::NotAllocated));
    assert!(!is_empty(&mut a));
    free(&mut a, second).unwrap();
    assert!(is_empty(&mut a));

    stress::<2, A>(make, 64, 12);
}

#[test]
fn guillotine_keeps_the_contract() {
    contract(GuillotineAllocator::<int>::from);
}
#[test]
fn shelf_keeps_the_contract() {
    contract(ShelfAllocator::<int>::from);
}
#[test]
fn packers_keep_the_contract() {
    // Without the limit of half a packer: the whole rectangle can be allocated.
    contract(|size| Packers::<int>::from(size).with_max_rect_size(size));
    contract(|size| Packers::<int, 2, ShelfAllocator>::from(size).with_max_rect_size(size));
}

#[test]
fn guillotine_works_in_3_dimensions() {
    stress::<3, GuillotineAllocator<int, 3>>(GuillotineAllocator::from, 32, 8);
    let mut a = GuillotineAllocator::<int, 3>::from(Vector([4, 4, 4]));
    let packed: Vec<_> = (0..8).map(|_| a.alloc_layout(Vector([2, 2, 2])).expect("8 cubes fill a cube")).collect();
    assert_eq!(packed.len(), 8);
    assert!(a.alloc_layout(Vector([1, 1, 1])).is_err());
}

#[test]
fn guillotine_works_with_floats() {
    let mut a = GuillotineAllocator::<f32, 2>::from(Vector([1., 1.]));
    let half = a.alloc_layout(Vector([0.5, 0.5])).unwrap();
    assert_eq!(half.rect.pos, Vector([0., 0.]));
    assert!(a.alloc_layout(Vector([1., 0.5])).is_ok());
    assert!(a.alloc_layout(Vector([0.5, 0.5])).is_ok());
    assert!(a.alloc_layout(Vector([0.1, 0.1])).is_err());
    free(&mut a, half).unwrap();
}

#[test]
fn guillotine_merges_the_neighbors_back() {
    let mut a = GuillotineAllocator::<int>::from(vec2i(16, 4));
    let packed: Vec<_> = (0..4).map(|_| a.alloc_layout(vec2i(4, 4)).unwrap()).collect();
    // The two freed squares in the middle are not 8 wide until they are merged.
    free(&mut a, packed[1]).unwrap();
    free(&mut a, packed[2]).unwrap();
    let big = a.alloc_layout(vec2i(8, 4)).expect("the neighbors are merged");
    assert_eq!(big.rect, Rect2i::new(vec2i(4, 0), vec2i(8, 4)));
}

#[test]
fn shelf_fills_a_row_then_opens_another() {
    let mut a = ShelfAllocator::<int>::from(vec2i(8, 8));
    let first = a.alloc_layout(vec2i(4, 3)).unwrap().rect;
    let second = a.alloc_layout(vec2i(4, 2)).unwrap().rect;
    let third = a.alloc_layout(vec2i(3, 2)).unwrap().rect;
    assert_eq!(first, Rect2i::new(vec2i(0, 0), vec2i(4, 3)));
    assert_eq!(second, Rect2i::new(vec2i(4, 0), vec2i(4, 2)));
    assert_eq!(third.pos, vec2i(0, 3), "the first shelf is full: a new one is opened above");
}

#[test]
fn shelf_gives_back_the_free_shelves() {
    let mut a = ShelfAllocator::<int>::from(vec2i(8, 8));
    let packed: Vec<_> = [3, 3, 2].iter().map(|h| a.alloc_layout(vec2i(8, *h)).unwrap()).collect();
    assert!(a.alloc_layout(vec2i(8, 1)).is_err());
    // The two shelves in the middle become one, which is as high as both.
    free(&mut a, packed[1]).unwrap();
    free(&mut a, packed[0]).unwrap();
    assert_eq!(a.alloc_layout(vec2i(8, 6)).unwrap().rect.pos, Vec2i::ZERO);
}

#[test]
fn realloc_gives_another_place_or_keeps_the_old_one() {
    let mut a = GuillotineAllocator::<int>::from(vec2i(8, 4));
    let small = a.alloc_layout(vec2i(2, 2)).unwrap();
    let bigger = a.realloc_layout(small.id(), small.rect.size, vec2i(8, 2)).unwrap();
    assert_eq!(bigger.rect.size, vec2i(8, 2));
    // Moved to the row below: the small one was still allocated while looking for a place.
    assert_eq!(bigger.rect.pos, vec2i(0, 2));
    // Too big for what is left: the old rectangle is still allocated.
    assert!(a.realloc_layout(bigger.id(), bigger.rect.size, vec2i(8, 4)).is_err());
    free(&mut a, bigger).unwrap();
    assert!(is_empty(&mut a));
}

#[test]
fn packers_try_the_newest_first_and_add_one_when_full() {
    let mut packers = Packers::<int>::from(vec2i(8, 8));
    let first: Vec<_> = (0..4).map(|_| packers.alloc_layout(vec2i(4, 4)).unwrap()).collect();
    assert!(first.iter().all(|p| p.packer == 0));
    assert_eq!(packers.page_len(), 1);

    let second = packers.alloc_layout(vec2i(4, 4)).unwrap();
    assert_eq!(second.packer, 1);
    assert_eq!(packers.page_len(), 2);

    // The packer 0 gets a free place, but the newest one is tried first.
    free(&mut packers, first[0]).unwrap();
    assert_eq!(packers.alloc_layout(vec2i(4, 4)).unwrap().packer, 1);
    // Until it is full: then the older one.
    for _ in 0..2 {
        assert_eq!(packers.alloc_layout(vec2i(4, 4)).unwrap().packer, 1);
    }
    assert_eq!(packers.alloc_layout(vec2i(4, 4)).unwrap().packer, 0);
    assert_eq!(packers.alloc_layout(vec2i(4, 4)).unwrap().packer, 2, "everything is full: a new packer is added at the end");
}

#[test]
fn packers_remove_the_empty_ones_without_moving_the_others() {
    let mut packers = Packers::<int>::from(vec2i(8, 8));
    let first: Vec<_> = (0..4).map(|_| packers.alloc_layout(vec2i(4, 4)).unwrap()).collect();
    let second = packers.alloc_layout(vec2i(4, 4)).unwrap();
    let third: Vec<_> = (0..4).map(|_| packers.alloc_layout(vec2i(4, 4)).unwrap()).collect();
    assert_eq!((second.packer, third[3].packer), (1, 2));

    // The packer 1 is kept while it has a rectangle, removed after.
    for p in &first[..3] {
        free(&mut packers, *p).unwrap();
        assert!(packers.has_packer(0));
    }
    free(&mut packers, first[3]).unwrap();
    assert!(!packers.has_packer(0) && packers.has_packer(1) && packers.has_packer(2));
    assert_eq!(packers.page_len(), 2);

    // The last ones are dropped, so the index doesn't grow forever.
    for p in &third {
        free(&mut packers, *p).unwrap();
    }
    assert!(!packers.has_packer(2));
    assert_eq!(packers.alloc_layout(vec2i(4, 4)).unwrap().packer, 1);
}

#[test]
fn packers_keep_the_last_one() {
    let mut packers = Packers::<int, 2, ShelfAllocator>::from(vec2i(8, 8)).with_max_rect_size(vec2i(8, 8));
    let p = packers.alloc_layout(vec2i(2, 2)).unwrap();
    free(&mut packers, p).unwrap();
    assert!(packers.has_packer(0));
    assert_eq!(packers.page_len(), 1);
    assert!(is_empty(&mut packers));
}

#[test]
fn packers_refuse_what_wastes_a_packer() {
    let packers = Packers::<int>::from(vec2i(8, 8));
    assert!(packers.accepts(vec2i(4, 4)));
    assert!(!packers.accepts(vec2i(5, 1)));
    assert!(!packers.accepts(vec2i(1, 5)));
    assert!(!packers.accepts(vec2i(0, 1)));

    let packers = packers.with_max_rect_size(vec2i(8, 2));
    assert!(packers.accepts(vec2i(8, 2)));
    assert!(!packers.accepts(vec2i(2, 3)));
}

struct Atlas512;
impl ConstPackerSize<int, 2> for Atlas512 {
    const SIZE: Vec2i = vec2i(512, 256);
}

#[test]
fn the_size_of_the_packers_can_be_known_at_compile_time() {
    let mut fixed = Packers::<int, 2, GuillotineAllocator, Fixed<Atlas512>>::from(vec2i(512, 256));
    assert_eq!(fixed.size(), vec2i(512, 256));
    assert_eq!(fixed.alloc_layout(vec2i(256, 128)).unwrap().rect.size, vec2i(256, 128));
    assert!(fixed.alloc_layout(vec2i(257, 1)).is_err());

    let mut square = Packers::<int, 2, GuillotineAllocator, Square<64>>::with_size_policy(Square);
    assert_eq!(square.size(), vec2i(64, 64));
    assert!(square.alloc_layout(vec2i(32, 32)).is_ok());
    assert!(square.alloc_layout(vec2i(33, 1)).is_err());
}

#[test]
#[should_panic(expected = "fixed")]
fn a_fixed_size_refuses_another_one() {
    let _ = Packers::<int, 2, GuillotineAllocator, Square<64>>::from(vec2i(32, 32));
}

#[test]
fn a_single_packer_is_full() {
    fn full<A: RectAllocator>() {
        let mut a = A::from(vec2i(8, 8));
        assert!(a.alloc_layout(vec2i(8, 8)).is_ok());
        assert!(a.alloc_layout(vec2i(1, 1)).is_err());
    }
    full::<GuillotineAllocator>();
    full::<ShelfAllocator>();
}

#[test]
fn the_error_says_why() {
    let mut a = GuillotineAllocator::<int>::from(vec2i(8, 8));
    assert_eq!(a.alloc_layout(vec2i(0, 3)), Err(PackError::Empty));
    assert_eq!(a.alloc_layout(vec2i(9, 1)), Err(PackError::TooBig));
    let whole = a.alloc_layout(vec2i(8, 8)).unwrap();
    assert_eq!(a.alloc_layout(vec2i(1, 1)), Err(PackError::NoSpace));
    free(&mut a, whole).unwrap();

    let mut packers = Packers::<int>::from(vec2i(8, 8));
    assert_eq!(packers.alloc_layout(vec2i(0, 1)), Err(PackError::Empty));
    assert_eq!(packers.alloc_layout(vec2i(5, 1)), Err(PackError::TooBig));
}

#[test]
fn an_allocator_is_made_from_its_size_or_is_empty_by_default() {
    fn check<A: RectAllocator>() {
        let mut a = A::from(vec2i(8, 8));
        assert_eq!(a.size(), vec2i(8, 8));
        assert!(a.alloc_layout(vec2i(2, 2)).is_ok());

        // A default one has no size: nothing fits.
        let mut empty = A::default();
        assert_eq!(empty.size(), Vec2i::ZERO);
        assert!(empty.alloc_layout(vec2i(1, 1)).is_err());
    }
    check::<GuillotineAllocator>();
    check::<ShelfAllocator>();
}

#[test]
fn packers_are_pages_of_the_size_of_a_packer() {
    fn pages<P: Pages>(p: &P) -> (Vec2i, usize) {
        (p.page_size(), p.page_len())
    }
    let mut packers = Packers::<int>::from(vec2i(8, 8));
    // No packer yet: the first one is made by the first allocation.
    assert_eq!(pages(&packers), (vec2i(8, 8), 0));
    let first = packers.alloc_layout(vec2i(4, 4)).unwrap();
    assert_eq!(pages(&packers), (vec2i(8, 8), 1));
    let others: Vec<_> = (0..4).map(|_| packers.alloc_layout(vec2i(4, 4)).unwrap()).collect();
    assert_eq!(pages(&packers).1, 2);
    // The packer that is empty is removed, so it doesn't count any more.
    for p in &others {
        free(&mut packers, *p).unwrap();
    }
    free(&mut packers, first).unwrap();
    assert_eq!(pages(&packers).1, 1, "the last packer is kept");

    let fixed = Packers::<int, 2, GuillotineAllocator, Square<64>>::default();
    assert_eq!(pages(&fixed), (vec2i(64, 64), 0));
}

#[test]
fn a_new_size_is_only_for_the_packers_created_after() {
    let mut a = Packers::<int, 2>::from(vec2i(8, 8));
    let small = a.alloc_layout(vec2i(4, 4)).unwrap();
    a.set_size_policy(vec2i(16, 16));
    assert_eq!((a.page_size(), a.max_rect_size()), (vec2i(16, 16), vec2i(8, 8)));
    // Still room in the old packer: it keeps its size.
    let beside = a.alloc_layout(vec2i(4, 4)).unwrap();
    assert_eq!(beside.packer, small.packer);
    // Too big for the old one: a new packer, of the new size.
    let big = a.alloc_layout(vec2i(8, 8)).unwrap();
    assert_ne!(big.packer, small.packer);
    assert!(a.alloc_layout(vec2i(8, 8)).is_ok(), "the new packer is 16 x 16");
    free(&mut a, small).unwrap();
    free(&mut a, beside).unwrap();
}
