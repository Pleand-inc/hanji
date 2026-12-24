(define (terminals look)
  (column
   :grow 1
   (agent-terminal :grow 1)
   (drawer :height (percent 40) :border-top (get look :edge))))

(define (window view)
  (let ((look (look-of view)))
    (column
     (tab-bar
      :height 32
      :background (get look :panel)
      :border-bottom (get look :edge))
     (row
      :grow 1
      (agent-list
       :width 240
       :background (get look :panel)
       :border-right (get look :edge))
      (terminals look)))))

(define-part :window window)
