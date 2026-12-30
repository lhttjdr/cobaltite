# T1189, review 1: RETURN; the PM cuts it
SEARCH ALL (searching.rs; COV-001 to 004, 011) is sound: it goes alone as T1189, one commit (split of 57125dcf5). Everything of JaCoCo (COV-005 to 009, 012 to 015, guide) goes to T1221 with points 1 to 4 of the review (its task file).
For T1189: the log with --nocapture and a grep for `Skipped` (compiled half of `search_all_is_counted`); one sentence in the guide and an example (valid programs no longer refused).
