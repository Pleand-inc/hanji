(define (agent-list-of view)
  (let ((look (look-in (get view :appearance)))
        (marked (id-of-marked view)))
    (column
     :grow 1
     (row
      :padding (get sizes :spacing-list)
      :gap (get sizes :spacing-control)
      ((line-of-list "+" "새 탭" 'new-tab) #f look)
      ((small-button "▾" "다른 폴더에서 새 탭 열기" 'open-folders) look))
     (scroll
      :grow 1
      :padding (get sizes :spacing-list)
      :gap (get sizes :spacing-rows)
      (map (lambda (tab) (row-of tab (equal? (get tab :id) marked) look))
           (get view :tabs)))
     (row
      :padding (get sizes :spacing-list)
      ((line-of-list "⚙︎" "설정" 'open-settings) (get view :settings) look)))))

(define-part :agent-list agent-list-of)
