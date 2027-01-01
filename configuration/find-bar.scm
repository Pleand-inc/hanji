(define (words-of-count search)
  (let ((count (get search :count)))
    (cond
     ((not count) "")
     ((zero? count) "없음")
     (else
      (string-append
       (number->string (get search :place))
       "/"
       (number->string count)
       (if (get search :more) "+" ""))))))

(define (find-bar-of view search)
  (let ((look (look-in (get view :appearance))))
    (row
     :padding spacing-control
     :gap spacing-in-row
     :align :center
     :background (get look :color-background-panel)
     :border (get look :color-border-edge)
     (row
      :grow 3
      :height size-control
      :padding spacing-control
      :radius radius-control
      :align :center
      :background (get look :color-background-shown)
      (text
       :grow 1
       :size text-small
       :color (get look :color-text-primary)
       :label "찾을 글"
       :find-field #t
       (get search :text)))
     (text
      :grow 2
      :size text-small
      :color (get look :color-text-quiet)
      (words-of-count search)))))

(define-part :find-bar find-bar-of)
