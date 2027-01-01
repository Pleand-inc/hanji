(define title-of-first-start '("Claude를 어느 폴더에서" "시작할까요?"))

(define (lines-of-title look)
  (map (lambda (words)
         (text
          :size (get sizes :text-title)
          :weight :bold
          :color (get look :color-text-primary)
          words))
       title-of-first-start))

(define (title-with-its-sentence look)
  (column
   :gap (get sizes :spacing-in-row)
   (column (lines-of-title look))
   (text
    :size (get sizes :text-body)
    :color (get look :color-text-quiet)
    "한 번만 고르면 돼요. 새 탭도 이 폴더에서 열려요.")))

(define (rows-of-folders folders look)
  (let ((chosen (chosen-among folders)) (gap (get sizes :spacing-rows)))
    (column
     :gap gap
     (column
      :gap gap
      (map (lambda (folder)
             (row-of-folder folder (string=? folder chosen) look))
           folders))
     (row-of-other-folders look))))

(define (first-start-of view folders)
  (let ((look (look-in (get view :appearance))))
    (column
     :grow 1
     :background (get look :color-background-page)
     :focus-border (get look :color-border-accent)
     (scroll
      :grow 1
      :padding (get sizes :spacing-page)
      :align :center
      (row :grow 1)
      (column
       :width (at-most (get sizes :size-start))
       :gap (get sizes :spacing-page)
       (title-with-its-sentence look)
       (rows-of-folders (with-added-folder folders) look)
       (main-button "시작" 'start-in-chosen-folder look))
      (row :grow 1)))))

(define-part :first-start first-start-of)
