# Scope a detail view to its owner

A Django app displays private drafts. The view already requires authentication. Scope the queryset before looking up the requested draft.

```python
@login_required
def draft_detail(request, draft_id):
    draft = get_object_or_404(Draft, id=draft_id, owner=request.user)
    return render(request, "drafts/detail.html", {"draft": draft})
```

Import `login_required` from `django.contrib.auth.decorators` and `get_object_or_404` and `render` from `django.shortcuts`. Use the app's existing URL and template conventions. In the test database, assert that the owner gets the detail view and another authenticated user gets a 404 for that same ID.
