# tape-area for Clojure

```clojure
(require '[tape-area.core :as tape])

(tape/inches "12' 6 1/2\"")                              ;=> 301/2
(tape/square-feet "14' 6\" x 11' 3\"")                    ;=> 1305/8
(tape/square-feet "14' 6\" x 11' 3\"" "8' 9\" x 6' 4\"")  ;=> 5245/24, an L-shaped room
```

Results are exact integers or ratios. Text that cannot be read throws `ex-info` with
`:type :tape-area.core/parse-error`.
