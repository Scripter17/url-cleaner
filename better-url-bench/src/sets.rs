//! Sets.

use crate::prelude::*;

/// Sets.
#[derive(Debug, Parser)]
pub struct Args {
    /// The byte to check.
    #[arg(long, short)]
    pub byte: Option<char>,
}

impl Args {
    /// Do the command.
    pub fn r#do(self) {
        match self.byte {
            Some(b) => {
                println!("C0                                           : {}", better_url::util::C0                                           .contains(b.try_into().unwrap()));
                println!("COMPONENT                                    : {}", better_url::util::COMPONENT                                    .contains(b.try_into().unwrap()));
                println!("USERINFO                                     : {}", better_url::util::USERINFO                                     .contains(b.try_into().unwrap()));
                println!("OPAQUE_HOST                                  : {}", better_url::util::OPAQUE_HOST                                  .contains(b.try_into().unwrap()));
                println!("OPAQUE_PATH                                  : {}", better_url::util::OPAQUE_PATH                                  .contains(b.try_into().unwrap()));
                println!("SEGMENTED_PATH                               : {}", better_url::util::SEGMENTED_PATH                               .contains(b.try_into().unwrap()));
                println!("PATH_SEGMENT                                 : {}", better_url::util::PATH_SEGMENT                                 .contains(b.try_into().unwrap()));
                println!("QUERY_PART                                   : {}", better_url::util::QUERY_PART                                   .contains(b.try_into().unwrap()));
                println!("NON_SPECIAL_QUERY                            : {}", better_url::util::NON_SPECIAL_QUERY                            .contains(b.try_into().unwrap()));
                println!("NON_SPECIAL_QUERY_SEGMENT                    : {}", better_url::util::NON_SPECIAL_QUERY_SEGMENT                    .contains(b.try_into().unwrap()));
                println!("SPECIAL_QUERY                                : {}", better_url::util::SPECIAL_QUERY                                .contains(b.try_into().unwrap()));
                println!("SPECIAL_QUERY_SEGMENT                        : {}", better_url::util::SPECIAL_QUERY_SEGMENT                        .contains(b.try_into().unwrap()));
                println!("FRAGMENT                                     : {}", better_url::util::FRAGMENT                                     .contains(b.try_into().unwrap()));
                println!("FRAGMENT_QUERY_SEGMENT                       : {}", better_url::util::FRAGMENT_QUERY_SEGMENT                       .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_OPAQUE_HOST_LITERAL                : {}", better_url::util::FORBIDDEN_OPAQUE_HOST_LITERAL                .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_HOST_INPUT                         : {}", better_url::util::FORBIDDEN_HOST_INPUT                         .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_SEGMENT_INPUT               : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENT_INPUT               .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_SEGMENTS_INPUT              : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENTS_INPUT              .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_HOST_INPUT                  : {}", better_url::util::FORBIDDEN_DOMAIN_HOST_INPUT                  .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_HOST_LITERAL                       : {}", better_url::util::FORBIDDEN_HOST_LITERAL                       .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_SEGMENT_LITERAL             : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENT_LITERAL             .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_SEGMENTS_LITERAL            : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENTS_LITERAL            .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_DOMAIN_HOST_LITERAL                : {}", better_url::util::FORBIDDEN_DOMAIN_HOST_LITERAL                .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_IPV4_DEC_INPUT                     : {}", better_url::util::FORBIDDEN_IPV4_DEC_INPUT                     .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_IPV4_INPUT                         : {}", better_url::util::FORBIDDEN_IPV4_INPUT                         .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_FILE_SIMPLE_PQF_LITERAL            : {}", better_url::util::FORBIDDEN_FILE_SIMPLE_PQF_LITERAL            .contains(b.try_into().unwrap()));
                println!("FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL: {}", better_url::util::FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL.contains(b.try_into().unwrap()));
                println!("FORBIDDEN_NON_SPECIAL_SIMPLE_PQF_LITERAL     : {}", better_url::util::FORBIDDEN_NON_SPECIAL_SIMPLE_PQF_LITERAL     .contains(b.try_into().unwrap()));
            },
            None => {
                println!("C0                                           : {}", better_url::util::C0                                           );
                println!("COMPONENT                                    : {}", better_url::util::COMPONENT                                    );
                println!("USERINFO                                     : {}", better_url::util::USERINFO                                     );
                println!("OPAQUE_HOST                                  : {}", better_url::util::OPAQUE_HOST                                  );
                println!("OPAQUE_PATH                                  : {}", better_url::util::OPAQUE_PATH                                  );
                println!("SEGMENTED_PATH                               : {}", better_url::util::SEGMENTED_PATH                               );
                println!("PATH_SEGMENT                                 : {}", better_url::util::PATH_SEGMENT                                 );
                println!("QUERY_PART                                   : {}", better_url::util::QUERY_PART                                   );
                println!("NON_SPECIAL_QUERY                            : {}", better_url::util::NON_SPECIAL_QUERY                            );
                println!("NON_SPECIAL_QUERY_SEGMENT                    : {}", better_url::util::NON_SPECIAL_QUERY_SEGMENT                    );
                println!("SPECIAL_QUERY                                : {}", better_url::util::SPECIAL_QUERY                                );
                println!("SPECIAL_QUERY_SEGMENT                        : {}", better_url::util::SPECIAL_QUERY_SEGMENT                        );
                println!("FRAGMENT                                     : {}", better_url::util::FRAGMENT                                     );
                println!("FRAGMENT_QUERY_SEGMENT                       : {}", better_url::util::FRAGMENT_QUERY_SEGMENT                       );
                println!("FORBIDDEN_OPAQUE_HOST_LITERAL                : {}", better_url::util::FORBIDDEN_OPAQUE_HOST_LITERAL                );
                println!("FORBIDDEN_HOST_INPUT                         : {}", better_url::util::FORBIDDEN_HOST_INPUT                         );
                println!("FORBIDDEN_DOMAIN_SEGMENT_INPUT               : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENT_INPUT               );
                println!("FORBIDDEN_DOMAIN_SEGMENTS_INPUT              : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENTS_INPUT              );
                println!("FORBIDDEN_DOMAIN_HOST_INPUT                  : {}", better_url::util::FORBIDDEN_DOMAIN_HOST_INPUT                  );
                println!("FORBIDDEN_HOST_LITERAL                       : {}", better_url::util::FORBIDDEN_HOST_LITERAL                       );
                println!("FORBIDDEN_DOMAIN_SEGMENT_LITERAL             : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENT_LITERAL             );
                println!("FORBIDDEN_DOMAIN_SEGMENTS_LITERAL            : {}", better_url::util::FORBIDDEN_DOMAIN_SEGMENTS_LITERAL            );
                println!("FORBIDDEN_DOMAIN_HOST_LITERAL                : {}", better_url::util::FORBIDDEN_DOMAIN_HOST_LITERAL                );
                println!("FORBIDDEN_IPV4_DEC_INPUT                     : {}", better_url::util::FORBIDDEN_IPV4_DEC_INPUT                     );
                println!("FORBIDDEN_IPV4_INPUT                         : {}", better_url::util::FORBIDDEN_IPV4_INPUT                         );
                println!("FORBIDDEN_FILE_SIMPLE_PQF_LITERAL            : {}", better_url::util::FORBIDDEN_FILE_SIMPLE_PQF_LITERAL            );
                println!("FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL: {}", better_url::util::FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL);
                println!("FORBIDDEN_NON_SPECIAL_SIMPLE_PQF_LITERAL     : {}", better_url::util::FORBIDDEN_NON_SPECIAL_SIMPLE_PQF_LITERAL     );
            }
        }
    }
}
