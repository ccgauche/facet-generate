package com.example

data class SignInView(
    val userId: com.example.UserId,
)

data class UserId(
    val value: String,
)

data class UserIdWrapper(
    val value: com.example.UserId,
)
