#[macro_export]
macro_rules! validate {
    ( $struct:ty { $( $field:ident : [ $( $rule:expr ),* $(,)? ] ),* $(,)? } ) => {
        impl $crate::structs::vendored::validators::Validate for $struct {
            fn check(&self) -> ::core::result::Result<(), $crate::meltdown::MeltDown> {
                $(
                    let __value = ::std::format!("{}", &self.$field);
                    for rule in <Self as $crate::structs::vendored::validators::Validate>::rules_for(stringify!($field)) {
                        rule.check(stringify!($field), &__value)?;
                    }
                )*
                ::core::result::Result::Ok(())
            }

            fn rules_for(field: &str) -> &'static [$crate::structs::vendored::validators::Rule] {
                $(
                    if field == stringify!($field) {
                        return &[ $( $rule ),* ];
                    }
                )*
                &[]
            }
        }
    };
}
