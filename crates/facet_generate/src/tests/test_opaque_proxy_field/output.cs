using CommunityToolkit.Mvvm.ComponentModel;
using Facet.Runtime.Serde;
using System.Collections.Generic;
using System.Collections.ObjectModel;

namespace Example;

public partial class SignInView : ObservableObject {
    [ObservableProperty]
    public required partial UserId UserId { get; set; }
}

public partial class UserId : ObservableObject {
    [ObservableProperty]
    public required partial string Value { get; set; }
}

public partial class UserIdWrapper : ObservableObject {
    [ObservableProperty]
    public required partial UserId Value { get; set; }
}
