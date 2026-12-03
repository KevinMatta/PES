import { ChangeDetectionStrategy, Component, input } from '@angular/core';

export interface CommentView {
  id: number;
  html: string;
}

@Component({
  selector: 'app-comment-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ul>
      @for (comment of comments(); track comment.id) {
        <li [innerHTML]="comment.html"></li>
      }
    </ul>
  `,
})
export class CommentListComponent {
  readonly comments = input.required<CommentView[]>();

  constructor() {
    console.log('comment list created');
  }
}
