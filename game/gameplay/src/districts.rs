// Each file stem also names its court builder. The permanent save code
// fixes the scenery slot. The client resolves the scene and score tokens.
#[macro_export]
macro_rules! districts {
    ($consume:ident) => {
        $consume! {
            Square square SQUARE 3 square_set Square,
            Aviary aviary AVIARY 1 home Aviary,
            Street street STREET 2 street Street,
            Garden garden GARDEN 4 garden_set Garden,
            Canal canal CANAL 5 canal Canal,
            Opera opera OPERA 6 opera_set Opera,
        }
    };
}

#[cfg(test)]
mod tests {
    // Reuse the actual six rows and append a seventh without a real court,
    // save code or district in the game. Count only registration work.
    macro_rules! trial {
        ($($rows:tt)*) => {
            probe! { $($rows)* Sample sample SAMPLE 7 sample_set Sample, }
        };
    }
    macro_rules! probe {
        ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
            const ENTRIES: &[(&str, u8, &str, &str)] = &[
                $((concat!(stringify!($file), ".toml"), $code, stringify!($scene), stringify!($theme)),)*
            ];
        };
    }
    districts!(trial);
    #[test]
    fn a_seventh_registration_keeps_the_six_permanent_places() -> Result<(), &'static str> {
        use crate::flight::journey::Place;
        let (sample, real) = ENTRIES.split_last().ok_or("empty district registry")?;
        assert_eq!(sample, &("sample.toml", 7, "sample_set", "Sample"));
        for &(file, code, _, _) in real {
            assert_eq!(Place::from_code(code).map(Place::file), Some(file));
        }
        assert_eq!(Place::from_code(sample.1), None);
        Ok(())
    }
}
