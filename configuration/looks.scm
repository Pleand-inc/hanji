(define light-look
  (table
   :text "#1d1d1f"
   :quiet "#55555c"
   :panel "#f3f3f5"
   :shown "#dcdce2"
   :hover "#e8e8ec"
   :edge "#cfcfd6"
   :blocked "#8a4300"
   :error "#b3261e"
   :done "#1b642a"))

(define dark-look
  (table
   :text "#e6e6e8"
   :quiet "#adadb5"
   :panel "#232326"
   :shown "#3f3f46"
   :hover "#2e2e33"
   :edge "#3f3f46"
   :blocked "#f0a35c"
   :error "#ff8a80"
   :done "#7fd08a"))

(define (look-of view)
  (if (eq? (get view :appearance) :dark)
      dark-look
      light-look))

(define (background-of is-shown look)
  (get look (if is-shown :shown :panel)))

(define (hover-background-of is-shown look)
  (get look (if is-shown :shown :hover)))

(define (name-weight is-shown)
  (if is-shown :bold :regular))
