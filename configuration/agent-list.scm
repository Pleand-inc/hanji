(define (agent-list-of view)
  (let ((look (look-in (get view :appearance))))
    (column
     :grow 1
     (scroll
      :grow 1
      :padding (get sizes :spacing-list)
      :gap (get sizes :spacing-rows)
      (map (lambda (tab) (row-of tab (is-shown tab view) look))
           (get view :tabs)))
     (row
      :padding (get sizes :spacing-list)
      :gap (get sizes :spacing-in-row)
      (button-of "새 탭" 'new-tab look)
      (button-of "폴더…" 'open-folders look)))))

(define-part :agent-list agent-list-of)
