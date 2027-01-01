(define (show-tab id)
  (when id (select-tab id)))

(define (show-tab-at place)
  (show-tab (id-at place (get (view) :tabs))))

(define (show-tab-after-steps steps)
  (show-tab (id-after-steps-around steps (view))))

(define (move-shown-tab steps)
  (let* ((now (view)) (place (place-after-steps steps now)))
    (when place
      (move-tab (get now :selected) place))))

(define (edit-name-of ids)
  (let ((id (id-in-or-shown ids (view))))
    (when id (edit-name id))))

(define (toggle-drawer)
  (let* ((now (view)) (id (get now :selected)))
    (when id
      (if (is-drawer-open now)
          (close-drawer id)
          (open-drawer id)))))

(define (move-keyboard)
  (let ((now (view)))
    (when (is-drawer-open now)
      (focus (terminal-without-keyboard now)))))

(define (close-what-has-keyboard)
  (let* ((now (view)) (id (get now :selected)))
    (case (what-has-keyboard now)
      ((:window) (close-window))
      ((:drawer) (close-drawer id))
      (else (close-tab id)))))

(define (close-tab-of ids)
  (if (null? ids)
      (close-what-has-keyboard)
      (close-tab (car ids))))

(define (show-menu-of-folders)
  (let ((folders (used-folders)))
    (if (refused? folders)
        folders
        (show-menu (entries-of-folders folders)))))

(define (choose-folder-of-tab)
  (choose-folder "새 탭을 열 폴더를 골라 주세요" 'open-tab-in))

(define (choose-other-start-folder)
  (choose-folder "Claude를 시작할 폴더를 골라 주세요" 'add-start-folder))

(define (add-start-folder folder)
  (set-value! 'added-start-folder folder)
  (set-value! 'chosen-start-folder folder))

(define (start-in-chosen-folder)
  (let ((folders (used-folders)))
    (if (refused? folders)
        folders
        (start-in (folder-to-start-in folders)))))

(define (save-setting option value)
  (save-option option value))

(define (choose-folder-of-new-tabs)
  (choose-folder "새 탭을 열 폴더를 골라 주세요"
                 'save-setting
                 :new-tab-folder))

(define (use-font-family family)
  (save-option :font-families (list family font-of-hangul)))

(define (step-font-size steps)
  (save-option :font-size (size-after-steps steps (view))))

(define-command 'new-tab :title "새 탭" (lambda () (open-tab)))
(define-command 'open-folders :title "다른 폴더에서 새 탭…" show-menu-of-folders)
(define-command 'open-tab-in (lambda (folder) (open-tab :folder folder)))
(define-command 'choose-tab-folder choose-folder-of-tab)
(define-command 'choose-start-folder
                (lambda (folder) (set-value! 'chosen-start-folder folder)))
(define-command 'choose-other-start-folder choose-other-start-folder)
(define-command 'add-start-folder add-start-folder)
(define-command 'start-in-chosen-folder start-in-chosen-folder)
(define-command 'open-tab-menu (lambda (id) (show-menu (entries-of-tab id))))
(define-command 'select-tab show-tab)
(define-command 'select-tab-at show-tab-at)
(define-command 'select-tab-before
                :title "이전 탭"
                (lambda () (show-tab-after-steps -1)))
(define-command 'select-tab-after
                :title "다음 탭"
                (lambda () (show-tab-after-steps 1)))
(define-command 'select-tab-to-check
                :title "확인할 다음 탭"
                (lambda () (show-tab (id-to-check (view)))))
(define-command 'move-tab-up :title "탭을 위로" (lambda () (move-shown-tab -1)))
(define-command 'move-tab-down :title "탭을 아래로" (lambda () (move-shown-tab 1)))
(define-command 'rename-tab :title "탭 이름 바꾸기" (lambda ids (edit-name-of ids)))
(define-command 'toggle-drawer :title "서랍 열고 닫기" toggle-drawer)
(define-command 'move-keyboard :title "에이전트와 서랍 오가기" move-keyboard)
(define-command 'close-tab :title "탭이나 서랍 닫기" (lambda ids (close-tab-of ids)))
(define-command 'toggle-quick-terminal
                :title "빠른 터미널"
                (lambda () (toggle-quick-terminal)))
(define-command 'save-setting save-setting)
(define-command 'choose-new-tab-folder
                :title "새 탭의 폴더 고르기…"
                choose-folder-of-new-tabs)
(define-command 'choose-font-family
                :title "글꼴 고르기…"
                (lambda () (choose-font 'use-font-family)))
(define-command 'use-font-family use-font-family)
(define-command 'make-font-smaller
                :title "글자 작게"
                (lambda () (step-font-size -1)))
(define-command 'make-font-larger :title "글자 크게" (lambda () (step-font-size 1)))
(define-command 'open-settings :title "설정" (lambda () (open-settings)))
(define-command 'close-settings (lambda () (close-settings)))
(define-command 'open-settings-file
                :title "설정 파일 열기"
                (lambda () (edit-configuration)))
(define-command 'open-settings-agent
                :title "Claude에게 설정 맡기기"
                (lambda () (open-tab-in-configuration)))
(define-command 'open-command-palette (lambda () (open-command-palette)))
