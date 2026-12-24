(ns tape-area.core-test
  (:require [clojure.test :refer [are deftest is testing]]
            [tape-area.core :as t]))

(deftest lengths
  (doseq [s ["12' 6\"" "12'-6\"" "12 ft 6 in" "12ft6in" "12 ft. 6 in." "12' 6" "12′ 6″" "12’ 6”"
             "12' 6''" "12.5" "12.5'"]]
    (is (= 150 (t/inches s)) s))
  (doseq [s ["6 1/2 in" "6-1/2\"" "6½\"" "6.5 in" "13/2 in"]]
    (is (= 13/2 (t/inches s)) s))
  (is (= 1 (t/inches "2.54 cm")))
  (is (= 25/2 (t/feet "12 ft 6 in"))))

(deftest areas
  (are [s n] (= n (t/square-feet s))
    "14' 6\" x 11' 3\"" 1305/8
    "12'-6\" × 10'-0\"" 125
    "12 ft 6 in by 10 ft" 125
    "10 X 12" 120
    "3 yd * 2 yd" 54)
  (testing "L-shaped room"
    (is (= 5245/24 (t/square-feet "14' 6\" x 11' 3\"" "8' 9\" x 6' 4\"")))))

(deftest bad-input
  (doseq [s ["" " " "abc" "12 apples" "-5" "1/0 in" "1,200" "6\" 12'" "5 5 5" "1.2.3" "'"
             "12' 6\" 3" "1/ in" "12--6" "12-" "12' 6'"]]
    (is (thrown? clojure.lang.ExceptionInfo (t/inches s)) s))
  (doseq [s ["10" "5 x 6 x 7" "x" "10 x" ""]]
    (is (thrown? clojure.lang.ExceptionInfo (t/square-feet s)) s)))
