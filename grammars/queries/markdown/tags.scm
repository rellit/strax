; Headings as definitions, for Strax's function list. Part of Strax (MIT).
; The number after `heading` is the level.

(atx_heading (atx_h1_marker) heading_content: (_) @name) @definition.heading.1
(atx_heading (atx_h2_marker) heading_content: (_) @name) @definition.heading.2
(atx_heading (atx_h3_marker) heading_content: (_) @name) @definition.heading.3
(atx_heading (atx_h4_marker) heading_content: (_) @name) @definition.heading.4
(atx_heading (atx_h5_marker) heading_content: (_) @name) @definition.heading.5
(atx_heading (atx_h6_marker) heading_content: (_) @name) @definition.heading.6
(setext_heading heading_content: (_) @name (setext_h1_underline)) @definition.heading.1
(setext_heading heading_content: (_) @name (setext_h2_underline)) @definition.heading.2
