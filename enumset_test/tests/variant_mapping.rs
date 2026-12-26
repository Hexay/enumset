use enumset::{EnumSet, EnumSetType};

macro_rules! single_variant {
    ($test:ident, $map:literal, $discriminant:literal, $bit:literal) => {
        #[test]
        fn $test() {
            #[derive(EnumSetType, Debug)]
            #[enumset(map = $map, repr = "u8")]
            enum Single {
                A = $discriminant,
            }

            let set = EnumSet::only(Single::A);
            assert_eq!(set.as_repr(), 1 << $bit);
            assert_eq!(set, EnumSet::all());
            assert_eq!(EnumSet::try_from_repr(set.as_repr()), Some(set));
            assert_eq!(set.into_iter().collect::<Vec<_>>(), [Single::A]);
        }
    };
}

single_variant!(single_lsb, "lsb", 5, 5);
single_variant!(single_msb, "msb", 0, 7);
single_variant!(single_mask, "mask", 4, 2);
single_variant!(single_compact, "compact", 200, 0);

#[test]
fn large_discriminants_are_not_equal() {
    #[derive(EnumSetType, Debug)]
    #[enumset(map = "mask")]
    enum Mask {
        A = 1 << 33,
        B = 1 << 62,
    }
    assert_ne!(Mask::A, Mask::B);

    #[derive(EnumSetType, Debug)]
    #[enumset(map = "compact")]
    enum Compact {
        A = 1,
        B = 0x1_0000_0001,
    }
    assert_ne!(Compact::A, Compact::B);
}
