(define (tab-in-bar tab view)
  (let ((look (look-of view)) (shown (is-shown tab view)))
    (row
     :grow 1
     :height 24
     :padding 4
     :radius 6
     :align :center
     :background (background-of shown look)
     :hover-background (hover-background-of shown look)
     :on-click (list 'select-tab (get tab :id))
     (text
      :size 12
      :weight (name-weight shown)
      :color (get look :text)
      (get tab :name)))))

(define (new-tab-button look)
  (row
   :width 44
   :height 24
   :padding 4
   :radius 6
   :align :center
   :hover-background (get look :hover)
   :on-click '(new-tab)
   (text :size 12 :color (get look :text) "새 탭")))

(define (tab-bar-of view)
  (row
   :padding 4
   :gap 4
   :align :center
   (map (lambda (tab) (tab-in-bar tab view)) (get view :tabs))
   (new-tab-button (look-of view))))

(define-part :tab-bar tab-bar-of)
