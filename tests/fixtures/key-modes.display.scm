
(make-music
  'RelativeOctaveMusic
  'element
  (make-music
    'SequentialMusic
    'elements
    (list (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 0)
                  (cons 6 0))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2)
            'pitch
            (ly:make-pitch 1 0))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 0)
                  (cons 6 0))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 0)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 -1/2)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 -1/2)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music 'BarCheck)
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 1/2)
                  (cons 4 0)
                  (cons 5 0)
                  (cons 6 0))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 0)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 -1/2)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 0)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 -1/2)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 0)
            'duration
            (ly:make-duration 2))
          (make-music 'BarCheck)
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 0)
                  (cons 1 -1/2)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 -1/2)
                  (cons 5 -1/2)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 0)
            'pitch
            (ly:make-pitch 1 0))
          (make-music 'BarCheck)
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 4 0)
                  (cons 5 0)
                  (cons 6 0)
                  (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 1/2))
            'tonic
            (ly:make-pitch -1 4))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2)
            'pitch
            (ly:make-pitch 0 4))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 6 -1/2)
                  (cons 0 0)
                  (cons 1 -1/2)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 -1/2)
                  (cons 5 -1/2))
            'tonic
            (ly:make-pitch -1 6 -1/2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 1 -1/2)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 3 1/2)
                  (cons 4 1/2)
                  (cons 5 0)
                  (cons 6 0)
                  (cons 0 1/2)
                  (cons 1 1/2)
                  (cons 2 0))
            'tonic
            (ly:make-pitch -1 3 1/2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 2)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 6 0)
                  (cons 0 0)
                  (cons 1 0)
                  (cons 2 0)
                  (cons 3 0)
                  (cons 4 0)
                  (cons 5 0))
            'tonic
            (ly:make-pitch -1 6))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 4)
            'duration
            (ly:make-duration 2))
          (make-music 'BarCheck)
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 0 -1/2)
                  (cons 1 -1/2)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 -1/2)
                  (cons 5 -1/2)
                  (cons 6 -1/2))
            'tonic
            (ly:make-pitch -1 0 -1/2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 2 0 -1/2)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 2 -1)
                  (cons 3 -1/2)
                  (cons 4 -1/2)
                  (cons 5 -1)
                  (cons 6 -1)
                  (cons 0 -1/2)
                  (cons 1 -1))
            'tonic
            (ly:make-pitch -1 2 -1))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 2 0 -1/2)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 5 1)
                  (cons 6 1/2)
                  (cons 0 1)
                  (cons 1 1)
                  (cons 2 1)
                  (cons 3 1)
                  (cons 4 1))
            'tonic
            (ly:make-pitch -1 5 1))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 6)
            'duration
            (ly:make-duration 2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 4 -3/4)
                  (cons 5 -3/4)
                  (cons 6 -3/4)
                  (cons 0 -3/4)
                  (cons 1 -3/4)
                  (cons 2 -3/4)
                  (cons 3 -1/4))
            'tonic
            (ly:make-pitch -1 4 -3/4))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 1 4 -1/2)
            'duration
            (ly:make-duration 2))
          (make-music 'BarCheck)
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 6 -1/2)
                  (cons 0 0)
                  (cons 1 -1/2)
                  (cons 2 -1/2)
                  (cons 3 0)
                  (cons 4 -1/2)
                  (cons 5 -1/2))
            'tonic
            (ly:make-pitch -1 6 -1/2))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 1)
            'pitch
            (ly:make-pitch 1 6 -1/2))
          (make-music
            'KeyChangeEvent
            'pitch-alist
            (list (cons 3 1/2)
                  (cons 4 1/2)
                  (cons 5 0)
                  (cons 6 0)
                  (cons 0 1/2)
                  (cons 1 0)
                  (cons 2 0))
            'tonic
            (ly:make-pitch -1 3 1/2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 3 1/2)
            'duration
            (ly:make-duration 1))
          (make-music 'BarEvent 'bar-type "|."))))

