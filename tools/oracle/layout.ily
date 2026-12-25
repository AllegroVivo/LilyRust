% Where LilyPond puts each grob, for comparing with LilyRust's layout (D33).
% For each system, once lines are broken, prints a line for each live grob in it:
%   <grob> col <x> sys <x> staff <y> X <extent> Y <extent>
% where col is the X offset from the grob's paper column (items only), sys the X offset
% from the system's first column, staff the Y offset from the staff (grobs in it only),
% and X and Y the grob's own extents, as [from to] or empty. A grob is named as in
% grobs.ily: <name>@<the moment it was made>, with #1, #2... in the order they were made
% when that names several. Numbers have 4 decimals, in staff spaces.
% Then, for emmentaler.txt, each glyph the line's stencils use, the stem attachment of
% each note head glyph, and the values that set LilyPond's line weights:
%   glyph <name> X <extent> Y <extent>
%   attach <name> <up or down> <x> <y>
%   setting <grob> <property> <value>
% And, for the stencils.txt files, the layer of each grob that draws something, and each
% shape it draws, counted from its own origin (D34):
%   draw <grob> layer <number>
%   draw <grob> glyph <name> <x> <y>
%   draw <grob> box X <extent> Y <extent> blot <diameter>
%   draw <grob> line X <extent> Y <extent> thickness <number>
%   draw <grob> dashes X <extent> Y <extent> thickness <number> on <length> off <length>
%        phase <how far into the first dash it starts>
% The digits of a clef's number are printed as one glyph, clefs.8 or clefs.15, since they're
% smaller than the time signature digits with the same names.

#(define layout-made '())

% Names are taken as grobs are made: a broken item's original has none by now.
#(define (layout-labels)
   (map (lambda (entry)
          (let* ((name (cadr entry))
                 (now (caddr entry))
                 (same (filter (lambda (other) (and (eq? (cadr other) name)
                                                    (equal? (caddr other) now)))
                               layout-made))
                 (label (format #f "~a@~a" name (ly:moment-main now))))
            (cons (car entry)
                  (if (null? (cdr same))
                      label
                      (format #f "~a#~a" label (1+ (list-index (lambda (other) (eq? other entry))
                                                               same)))))))
        layout-made))

#(define (layout-number x) (format #f "~,4f" (if (< (abs x) 0.00005) 0 x)))

% Glyph sizes need more digits than positions, which add many of them up.
#(define (layout-size x) (format #f "~,7f" (if (< (abs x) 0.00000005) 0 x)))

#(define (layout-extent extent)
   (if (or (not (pair? extent)) (interval-empty? extent))
       "empty"
       (format #f "[~a ~a]" (layout-number (car extent)) (layout-number (cdr extent)))))

% Whether `grob` hangs from `staff` on the Y axis.
#(define (layout-in? grob staff)
   (let ((parent (ly:grob-parent grob Y)))
     (and (ly:grob? parent) (or (eq? parent staff) (layout-in? parent staff)))))

% The glyphs in a stencil expression, as (name X-extent Y-extent). A string's glyphs
% are measured as the string sets them.
#(define (layout-glyphs expr)
   (cond ((not (and (pair? expr) (list? expr))) '())
         ((eq? (car expr) 'named-glyph)
          (let ((glyph (ly:font-get-glyph (cadr expr) (caddr expr))))
            (list (list (caddr expr) (ly:stencil-extent glyph X) (ly:stencil-extent glyph Y)))))
         ((eq? (car expr) 'glyph-string)
          (map (lambda (entry) (list (list-ref entry 4) (cons 0 (car entry)) (cadr entry)))
               (list-ref expr 5)))
         (else (append-map layout-glyphs (filter pair? (cdr expr))))))

% The shapes in a stencil expression, moved by `x` and `y`, as the probe prints them.
#(define (layout-shapes expr x y)
   (let ((box (lambda (kind left right bottom top key width)
                (list (format #f "~a X ~a Y ~a ~a ~a" kind
                              (layout-extent (cons (+ x left) (+ x right)))
                              (layout-extent (cons (+ y bottom) (+ y top)))
                              key (layout-number width))))))
     (if (not (pair? expr)) ; \bar "" has an empty stencil.
         '()
         (case (car expr)
           ((translate-stencil)
            (layout-shapes (caddr expr) (+ x (car (cadr expr))) (+ y (cdr (cadr expr)))))
           ((combine-stencil)
            (append-map (lambda (part) (layout-shapes part x y)) (cdr expr)))
           ((named-glyph)
            (list (format #f "glyph ~a ~a ~a" (caddr expr) (layout-number x) (layout-number y))))
           ((utf-8-string) (layout-shapes (list-ref expr 3) x y))
           ((glyph-string)
            (let ((at x))
              (map (lambda (entry)
                     (let ((shape (format #f "glyph ~a ~a ~a" (list-ref entry 4)
                                          (layout-number (+ at (list-ref entry 2)))
                                          (layout-number (+ y (list-ref entry 3))))))
                       (set! at (+ at (car entry)))
                       shape))
                   (list-ref expr 5))))
           ((round-filled-box)
            (apply (lambda (left right bottom top blot)
                     (box "box" (- left) right (- bottom) top "blot" blot))
                   (cdr expr)))
           ((draw-line)
            (apply (lambda (width x1 y1 x2 y2)
                     (box "line" (min x1 x2) (max x1 x2) (min y1 y2) (max y1 y2)
                          "thickness" width))
                   (cdr expr)))
           ((dashed-line)
            (apply (lambda (width on off x1 y1 phase)
                     (list (format #f "~a on ~a off ~a phase ~a"
                                   (car (box "dashes" (min 0 x1) (max 0 x1) (min 0 y1) (max 0 y1)
                                             "thickness" width))
                                   (layout-number on) (layout-number off) (layout-number phase))))
                   (cdr expr)))
           (else (list (format #f "unknown ~a" (car expr))))))))

% The name of a clef number's glyph, or #f for other grobs.
#(define (layout-clef-number grob)
   (and (eq? (grob::name grob) 'ClefModifier)
        (string-append "clefs." (cadr (ly:grob-property grob 'text)))))

#(define (layout-drawing grob labels)
   (let* ((label (or (assq-ref labels grob) (assq-ref labels (ly:grob-original grob))))
          (stencil (ly:grob-property grob 'stencil))
          (number (layout-clef-number grob))
          (all (if (ly:stencil? stencil) (layout-shapes (ly:stencil-expr stencil) 0 0) '()))
          (shapes (if number
                      (let ((at (cddr (string-split (car all) #\space))))
                        (list (format #f "glyph ~a~{ ~a~}" number at)))
                      all)))
     (if (null? shapes)
         '()
         (map (lambda (shape) (format #f "draw ~a ~a\n" label shape))
              (cons (format #f "layer ~a" (ly:grob-property grob 'layer 1)) shapes)))))

#(define layout-settings
   '((StaffSymbol ledger-line-thickness)
     (Stem thickness)
     (BarLine hair-thickness thick-thickness kern)
     (LedgerLineSpanner length-fraction minimum-length-fraction)))

#(define (layout-line grob system staff origin labels)
   (let* ((label (or (assq-ref labels grob) (assq-ref labels (ly:grob-original grob))))
          (item (ly:item? grob))
          (extent (lambda (axis)
                    (let ((stencil (ly:grob-property grob 'stencil)))
                      ; Ledger lines have no extents, only a stencil.
                      (if (and (eq? (grob::name grob) 'LedgerLineSpanner) (ly:stencil? stencil))
                          (ly:stencil-extent stencil axis)
                          (ly:grob-extent grob grob axis))))))
     (string-append
      label
      (if item
          (format #f " col ~a" (layout-number (ly:grob-relative-coordinate
                                               grob (ly:item-get-column grob) X)))
          "")
      (format #f " sys ~a" (layout-number (- (ly:grob-relative-coordinate grob system X) origin)))
      (if (or (eq? grob staff) (layout-in? grob staff))
          (format #f " staff ~a" (layout-number (- (ly:grob-relative-coordinate grob system Y)
                                                   (ly:grob-relative-coordinate staff system Y))))
          "")
      (format #f " X ~a Y ~a\n" (layout-extent (extent X)) (layout-extent (extent Y))))))

#(define (layout-metrics grobs)
   (delete-duplicates
    (append-map
     (lambda (grob)
       (let* ((stencil (ly:grob-property grob 'stencil))
              (number (layout-clef-number grob))
              (all (if (ly:stencil? stencil) (layout-glyphs (ly:stencil-expr stencil)) '()))
              (glyphs (if number
                          (list (list number
                                      (cons 0 (apply + (map cdadr all)))
                                      (cons (apply min (map caaddr all)) (apply max (map cdaddr all)))))
                          all))
              (attach (ly:grob-property grob 'stem-attachment))
              (stem (ly:grob-object grob 'stem))
              (settings (or (assq-ref layout-settings (grob::name grob)) '())))
         (append
          (map (lambda (glyph)
                 (format #f "glyph ~a X [~a ~a] Y [~a ~a]\n" (car glyph)
                         (layout-size (caadr glyph)) (layout-size (cdadr glyph))
                         (layout-size (caaddr glyph)) (layout-size (cdaddr glyph))))
               glyphs)
          (if (and (pair? attach) (ly:grob? stem) (pair? glyphs))
              (list (format #f "attach ~a ~a ~a ~a\n" (caar glyphs)
                            (if (> (ly:grob-property stem 'direction) 0) "up" "down")
                            (layout-size (car attach)) (layout-size (cdr attach))))
              '())
          (map (lambda (key)
                 (format #f "setting ~a ~a ~a\n" (grob::name grob) key
                         (ly:grob-property grob key)))
               settings))))
     grobs)))

#(define (layout-system system)
   (let* ((labels (layout-labels))
          (grobs (filter grob::name
                         (ly:grob-array->list (ly:grob-object system 'all-elements))))
          (staff (find (lambda (grob) (eq? (grob::name grob) 'VerticalAxisGroup)) grobs))
          (origin (ly:grob-relative-coordinate (ly:spanner-bound system LEFT) system X)))
     (format #t "setting System line-thickness ~a\n"
             (layout-number (ly:output-def-lookup (ly:grob-layout system) 'line-thickness)))
     (format #t "~{~a~}" (sort (layout-metrics grobs) string<?))
     (format #t "~{~a~}" (sort (map (lambda (grob) (layout-line grob system staff origin labels))
                                   grobs)
                              string<?))
     (format #t "~{~a~}" (sort (append-map (lambda (grob) (layout-drawing grob labels)) grobs)
                              string<?))))

#(define (layout context)
   (if (eq? (ly:context-name context) 'Score)
       (make-engraver
        (acknowledgers
         ((grob-interface engraver grob source)
          (set! layout-made (append layout-made
                                    (list (list grob (grob::name grob) (ly:context-current-moment context))))))))
       (make-engraver)))

% One line, however long the music is.
\paper { paper-width = 2000\mm line-width = 1900\mm ragged-right = ##t }

\layout {
  \context {
    \Score
    \consists #layout
    \override System.after-line-breaking = #layout-system
  }
}
