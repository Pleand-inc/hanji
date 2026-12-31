(set-options!
 :new-tab-folder "~/"
 :new-tab-command (claude-command)
 :new-tab-resume-command (claude-resume-command)
 :start-agents :when-shown
 :start-maximised #f
 :notifications #t
 :font-size 14
 :window-padding-x 8
 :bright-bold #f
 :opacity 1
 :cursor-shape :block
 :cursor-blink #f
 :copy-on-select #t
 :option-key :alt
 :quick-terminal-position :top
 :quick-terminal-size 40
 :quick-terminal-autohide #t
 :relay #f)

(define named-colors
  '("#000000" "#c23621" "#258224" "#916e00"
    "#2e58c8" "#a032a0" "#147d8c" "#969696"
    "#646464" "#de503c" "#3ca53c" "#b48c14"
    "#5a82eb" "#c35ac3" "#32a0af" "#ebebeb"))

(set-options!
 :light-colors
 (table
  :foreground "#1d1d1f"
  :bold #f
  :background "#ffffff"
  :cursor "#1d1d1f"
  :cursor-text #f
  :selection "#b3d7ff"
  :selection-text #f
  :palette named-colors)
 :dark-colors
 (table
  :foreground "#e6e6e8"
  :bold #f
  :background "#1c1c1e"
  :cursor "#e6e6e8"
  :cursor-text #f
  :selection "#3f638b"
  :selection-text #f
  :palette named-colors))
