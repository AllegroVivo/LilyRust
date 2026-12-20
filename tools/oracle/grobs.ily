% The grobs LilyPond makes while it translates, for comparing with LilyRust (D25, D27).
% For each score, once translation is over (before layout), prints:
%   System from <grob> to <grob>                  its bounds
%   @<moment>                                     for each moment that grobs were made at
%   <name> by <context>/<translator>              for each grob made then, sorted
%     X <grob>                                    its parents
%     Y <grob>
%     <property> <value>                          what was set on it, sorted
% A grob is written as <name>@<the moment it was made>, and the System as System.
% Properties that layout works out from others, or that we don't keep yet, are left out.

#(define grobs-left-out
   '(; Worked out when read.
     axis-group-parent-X axis-group-parent-Y pure-relevant-grobs pure-Y-common
     ; Containers that never compare equal.
     Y-extent vertical-skylines
     ; Not kept yet.
     bounded-by-me))

#(define grobs-names
   (sort (delete-duplicates (append all-backend-properties all-internal-grob-properties))
         symbol<?))

#(define (grobs-ref grob made)
   (let ((entry (assq grob made)))
     (if entry
         (format #f "~a@~a" (grob::name grob) (ly:moment-main (cadr entry)))
         (format #f "~a" (grob::name grob)))))

#(define (grobs-value value made)
   (cond ((ly:moment? value) (format #f "(moment ~s)" (format #f "~a" (ly:moment-main value))))
         ((ly:grob? value) (grobs-ref value made))
         ((ly:grob-array? value)
          (format #f "[~{~a~^ ~}]"
                  (map (lambda (grob) (grobs-ref grob made)) (ly:grob-array->list value))))
         ((pair? value)
          (format #f "(~a . ~a)" (grobs-value (car value) made) (grobs-value (cdr value) made)))
         (else (format #f "~s" value))))

% What was set on `grob`: properties that differ from its defaults, and objects.
#(define (grobs-set grob made)
   (filter-map
    (lambda (name)
      (let ((data (ly:grob-property-data grob name))
            (default (assq name (ly:grob-basic-properties grob)))
            (object (ly:grob-object grob name)))
        (cond ((memq name grobs-left-out) #f)
              ((and (or default (not (null? data)))
                    (not (and default (equal? (cdr default) data))))
               (format #f "  ~a ~a\n" name (grobs-value data made)))
              ((not (null? object)) (format #f "  ~a ~a\n" name (grobs-value object made)))
              (else #f))))
    grobs-names))

#(define (grobs-translator source)
   (let ((text (format #f "~a" source)))
     ; It reads #<Translator Name >.
     (substring text 13 (- (string-length text) 2))))

#(define (grobs-block entry made)
   (let* ((grob (car entry))
          (parent (lambda (axis label)
                    (let ((parent (ly:grob-parent grob axis)))
                      (if parent (format #f "  ~a ~a\n" label (grobs-ref parent made)) "")))))
     (string-append
      (format #f "~a by ~a/~a\n" (grob::name grob) (caddr entry) (cadddr entry))
      (parent X "X") (parent Y "Y")
      (apply string-append (grobs-set grob made)))))

#(define (grobs context)
   (let ((made '()))
     (make-engraver
      (acknowledgers
       ((grob-interface engraver grob source)
        (set! made (cons (list grob (ly:context-current-moment context)
                               (ly:context-name (ly:translator-context source))
                               (grobs-translator source))
                         made))))
      ((finalize engraver)
       (let ((system (ly:context-property context 'rootSystem))
             (made (reverse made)))
         (format #t "System from ~a to ~a\n"
                 (grobs-ref (ly:spanner-bound system LEFT) made)
                 (grobs-ref (ly:spanner-bound system RIGHT) made))
         (let loop ((rest made))
           (if (pair? rest)
               (let* ((now (cadr (car rest)))
                      (these (take-while (lambda (entry) (equal? (cadr entry) now)) rest)))
                 (format #t "@~a\n~{~a~}" (ly:moment-main now)
                         (sort (map (lambda (entry) (grobs-block entry made)) these) string<?))
                 (loop (drop rest (length these)))))))))))

\layout {
  \context { \Score \consists #grobs }
}
