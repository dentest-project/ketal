Feature: Update my personal information
  Signed in people change their username, email and, if they want, their password.
  Nobody else may use the same username or email.

  Background:
    Given these people are registered:
      | username | email             | password      |
      | Alice    | alice@example.com | correct horse |
      | Bob      | bob@example.com   | correct horse |
    And I am signed in as Alice

  Scenario: Changing the username and email
    When I want to update my personal information with:
      | username | Alicia             |
      | email    | alicia@example.com |
    Then the answer contains:
      | username | Alicia             |
      | email    | alicia@example.com |

  Scenario: The password is kept when no new one is given
    When I want to update my personal information with:
      | username | Alicia             |
      | email    | alicia@example.com |
    And I want to login with:
      | subject  | Alicia        |
      | password | correct horse |
    Then it succeeds

  Scenario: Changing the password
    When I want to update my personal information with:
      | username | Alice             |
      | email    | alice@example.com |
      | password | battery staple    |
    And I want to login with:
      | subject  | Alice          |
      | password | battery staple |
    Then it succeeds

  Scenario: Keeping my own username and email
    When I want to update my personal information with:
      | username | Alice             |
      | email    | alice@example.com |
    Then it succeeds

  Scenario: The username belongs to someone else
    When I want to update my personal information with:
      | username | Bob               |
      | email    | alice@example.com |
    Then it fails because the user already exists

  Scenario: The email belongs to someone else
    When I want to update my personal information with:
      | username | Alice           |
      | email    | bob@example.com |
    Then it fails because the user already exists

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to update my personal information with:
      | username | Alicia             |
      | email    | alicia@example.com |
    Then I am denied access
