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

(define-command 'new-tab (lambda () (open-tab)))
(define-command 'open-folders show-menu-of-folders)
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
(define-command 'select-tab-before (lambda () (show-tab-after-steps -1)))
(define-command 'select-tab-after (lambda () (show-tab-after-steps 1)))
(define-command 'select-tab-to-check
                (lambda () (show-tab (id-to-check (view)))))
(define-command 'move-tab-up (lambda () (move-shown-tab -1)))
(define-command 'move-tab-down (lambda () (move-shown-tab 1)))
(define-command 'rename-tab (lambda ids (edit-name-of ids)))
(define-command 'toggle-drawer toggle-drawer)
(define-command 'move-keyboard move-keyboard)
(define-command 'close-tab (lambda ids (close-tab-of ids)))
(define-command 'toggle-quick-terminal (lambda () (toggle-quick-terminal)))
(define-command 'save-setting save-setting)
(define-command 'choose-new-tab-folder choose-folder-of-new-tabs)
(define-command 'choose-font-family (lambda () (choose-font 'use-font-family)))
(define-command 'use-font-family use-font-family)
(define-command 'make-font-smaller (lambda () (step-font-size -1)))
(define-command 'make-font-larger (lambda () (step-font-size 1)))
(define-command 'open-settings (lambda () (open-settings)))
(define-command 'close-settings (lambda () (close-settings)))
(define-command 'open-settings-file (lambda () (edit-configuration)))
(define-command 'open-settings-agent (lambda () (open-tab-in-configuration)))
