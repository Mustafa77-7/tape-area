(ns tape-area.core
  "Parse tape-measure lengths such as 12' 6 1/2\" and work out square footage.
  Arithmetic is exact: results are integers or ratios."
  (:require [clojure.string :as str]))

(def ^:private unit->inches
  {:yd 36, :ft 12, :in 1, :m 10000/254, :cm 100/254, :mm 10/254})

(def ^:private word->unit
  (into {}
        (for [[unit words] {:yd ["yd" "yds" "yard" "yards"]
                            :ft ["ft" "foot" "feet"]
                            :in ["in" "inch" "inches"]
                            :m  ["m" "meter" "meters" "metre" "metres"]
                            :cm ["cm"]
                            :mm ["mm"]}
              word words]
          [word unit])))

(def ^:private vulgar
  {"½" 1/2, "¼" 1/4, "¾" 3/4, "⅛" 1/8, "⅜" 3/8, "⅝" 5/8, "⅞" 7/8, "⅓" 1/3, "⅔" 2/3})

(def ^:private token-pattern
  (re-pattern
   (str "^\\s*(?:"
        "([0-9]+)/([0-9]+)(?![0-9./])"
        "|([0-9]+\\.[0-9]*|\\.[0-9]+)(?![0-9./])"
        "|([0-9]+)(?![0-9./])"
        "|([½¼¾⅛⅜⅝⅞⅓⅔])"
        "|([\"″”]|['′’]{2})"
        "|(['′’])"
        "|(\\p{L}+)(?:\\.(?![0-9]))?"
        "|(-)(?=\\s*[^\\s-])"
        ")")))

(defn- fail [message text]
  (throw (ex-info message {:type ::parse-error, :text text})))

(defn- whole [s] (bigint (BigInteger. ^String s)))

(defn- tokens [text]
  (loop [s (str/trimr text), out []]
    (if (= s "")
      out
      (let [[match top bottom dec int-part frac inch foot word]
            (or (re-find token-pattern s) (fail "cannot read measurement" text))
            token (cond
                    top      (if (zero? (whole bottom))
                               (fail "fraction with zero denominator" text)
                               [:frac (/ (whole top) (whole bottom))])
                    dec      [:dec (rationalize (bigdec (cond-> dec (str/ends-with? dec ".") (str "0"))))]
                    int-part [:whole (whole int-part)]
                    frac     [:frac (vulgar frac)]
                    inch     [:unit :in]
                    foot     [:unit :ft]
                    word     [:unit (or (word->unit (str/lower-case word)) (fail "unknown unit" text))]
                    :else    (when (empty? out) (fail "a length cannot start with -" text)))]
        (recur (subs s (count match)) (cond-> out token (conj token)))))))

(defn- tokens->inches [toks default text]
  (when (empty? toks) (fail "empty measurement" text))
  (loop [[[kind value] & more] toks, last-unit nil, total 0]
    (when (= kind :unit) (fail "unit without a number" text))
    (let [frac?       (and (= kind :whole) (= :frac (ffirst more)))
          value       (if frac? (+ value (second (first more))) value)
          more        (if frac? (next more) more)
          [kind unit] (first more)
          unit        (cond
                        (= kind :unit)    unit
                        kind              (fail "number without a unit" text)
                        (nil? last-unit)  default
                        (= last-unit :ft) :in
                        :else             (fail "number without a unit" text))
          total       (+ total (* value (unit->inches unit)))]
      (when (and last-unit (>= (unit->inches unit) (unit->inches last-unit)))
        (fail "units must go from large to small" text))
      (if-let [more (next more)]
        (recur more unit total)
        total))))

(defn inches
  "Reads a length and returns it in inches. A number with no unit is taken as feet.
  Throws ex-info with :type :tape-area.core/parse-error when the text cannot be read."
  [text]
  (tokens->inches (tokens text) :ft text))

(defn feet
  "Reads a length and returns it in feet."
  [text]
  (/ (inches text) 12))

(defn square-feet
  "Reads two lengths joined by x, ×, * or \"by\" and returns the rectangle's area in square feet.
  If only one side has a unit, the other borrows it. With several texts, returns the total,
  which covers L-shaped rooms."
  ([text]
   (let [sides (str/split text #"(?i)x|×|\*|by" -1)]
     (when (not= 2 (count sides))
       (fail "expected two lengths, such as 12' x 10'" text))
     (let [[a b]      (map tokens sides)
           first-unit (fn [toks] (or (some (fn [[k v]] (when (= k :unit) v)) toks) :ft))]
       (/ (* (tokens->inches a (first-unit b) text)
             (tokens->inches b (first-unit a) text))
          144))))
  ([text & more]
   (transduce (map square-feet) + (cons text more))))
