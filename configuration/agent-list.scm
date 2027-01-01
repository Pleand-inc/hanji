(define (words-to-check count)
  (string-append "확인할 탭 " (number->string count) "개"))

(define (place-of-the-line-to-check count look)
  (if (zero? count)
      (row :height size-line)
      ((line-of-list "→" (words-to-check count) 'select-tab-to-check) #f look)))

(define (agent-list-of view)
  (let ((look (look-in (get view :appearance)))
        (marked (id-of-marked view)))
    (column
     :grow 1
     (row
      :padding spacing-list
      :gap spacing-control
      ((line-of-list "+" "새 탭" 'new-tab) #f look)
      ((small-button "▾" "다른 폴더에서 새 탭 열기" 'open-folders) look))
     (scroll
      :grow 1
      :padding spacing-list
      :gap spacing-rows
      (map (lambda (tab) (row-of tab (equal? (get tab :id) marked) look))
           (get view :tabs)))
     (column
      :padding spacing-list
      :gap spacing-rows
      (place-of-the-line-to-check (count-to-check view) look)
      ((line-of-list "⚙︎" "설정" 'open-settings) (get view :settings) look)))))

(define-part :agent-list agent-list-of)
