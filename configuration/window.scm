(define (height-of-drawer)
  (apply percent (cdr (get sizes :size-drawer))))

(define (terminals look)
  (column
   :grow 1
   (agent-terminal :grow 1)
   (drawer
    :height (height-of-drawer)
    :border-top (get look :color-border-edge))))

(define (window view)
  (let ((look (look-in (get view :appearance))))
    (row
     (agent-list
      :width (get sizes :size-list)
      :background (get look :color-background-panel)
      :border-right (get look :color-border-edge))
     (terminals look))))

(define-part :window window)
