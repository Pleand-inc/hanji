(define (tab-in-bar tab shown look)
  (row
   :grow 1
   :height (get sizes :size-control)
   :padding (get sizes :spacing-control)
   :radius (get sizes :radius-control)
   :align :center
   :background (background-of shown look)
   :hover-background (hover-background-of shown look)
   :pressed-background (get look :color-background-shown)
   :on-click (list 'select-tab (get tab :id))
   (text
    :size (get sizes :text-small)
    :weight (name-weight shown)
    :color (get look :color-text-primary)
    (get tab :name))))

(define (tab-bar-of view)
  (let ((look (look-in (get view :appearance)))
        (marked (id-of-marked view)))
    (row
     :grow 1
     :padding (get sizes :spacing-bar)
     :gap (get sizes :spacing-bar)
     :align :center
     (map (lambda (tab) (tab-in-bar tab (equal? (get tab :id) marked) look))
          (get view :tabs))
     (button-of "새 탭" 'new-tab look))))

(define-part :tab-bar tab-bar-of)
