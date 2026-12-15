Feature: Pull features
  Members allowed to pull a project get its features written in Gherkin with their pull token,
  to use them in their code base. Draft features are left out. The fixtures a feature uses open
  its background: one given step per entity, with a table giving the name of each fixture and
  the value of each of its properties and associations.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permissions write and pull
    And Charlie is a member of the project "Rocket" with the permissions write and pull
    And the project "Rocket" has the tag "smoke test" coloured "#ff0000"
    And "root of Rocket" contains the folder "Accounts"
    And "Accounts" contains the feature "Sign up"
    And "Accounts" contains the feature "Sign out"
    And "root of Rocket" contains the feature "Home"
    And "Sign up" has the scenario "Common"
    And the scenario "Common" of "Sign up" is the background
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the then step "I see {message}"
    And the project "Rocket" has the given step "these accounts exist" with a table parameter
    And the project "Rocket" has the then step "I receive the email" with a multiline parameter
    And the scenario "Common" of "Sign up" uses the step "these accounts exist"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And the scenario "Signing up" of "Sign up" uses the step "I see {message}"
    And the scenario "Signing up" of "Sign up" uses the step "I receive the email"

  Scenario: Pulling the features
    Given I am signed in as Bob
    When I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    And I want to tag the feature with:
      | feature | Sign up    |
      | tag     | smoke test |
    And I want to tag the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
      | tag      | smoke test |
    And I want to fill the table parameter with:
      | feature       | Sign up                     |
      | scenario step | Given these accounts exist |
      | table         | name, role; Ada, admin      |
      | header row    | yes                         |
      | header column | no                          |
    And I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | placeholder   | username                           |
    And I want to fill the inline parameter with:
      | feature       | Sign up                |
      | scenario step | Then I see {message}   |
      | step part     | message                |
      | content       | Welcome                |
    And I want to write the multiline parameter with:
      | feature       | Sign up                 |
      | scenario step | And I receive the email  |
      | content       | Welcome aboard          |
    And I want to fill the examples with:
      | feature  | Sign up              |
      | scenario | Signing up           |
      | examples | username: alice, bob |
    And I want to mark the feature ready to dev with:
      | feature | Sign up |
    And I want to mark the feature ready to dev with:
      | feature | Home |
    And I want to reveal my pull token with:
      | project | Rocket |
    And I want to pull the features with:
      | pull token                | pull token 1 |
      | inline parameter wrapper  | "            |
    Then the answer lists:
      | display path           | path                      |
      | / / Accounts / Sign up | /accounts/sign-up.feature |
      | / / Home               | /home.feature             |
    And the feature of the listed item with the path "/accounts/sign-up.feature" reads, where USERNAME stands for the placeholder username:
      ```
      @smoketest
      Feature: Sign up
        Visitors create their own account

        Background:
          Given these accounts exist
            | name | role  |
            | Ada  | admin |

        @smoketest
        Scenario outline: Signing up
          Given I am signed in as "USERNAME"
          Then I see "Welcome"
          And I receive the email
            """
            Welcome aboard
            """
          Examples:
            | username |
            | alice    |
            | bob      |

      ```

  Scenario: The fixtures a feature uses open its background
    Given the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string; age: integer?" and the associations "dentist: one Dentist as patients: many"
    And the domain entity "Dentist" has the fixture "Dr Martin" with the values "surname = Martin"
    And the domain entity "Patient" has the fixture "Ada" with the values "email = ada@example.com; age = 36" and the links "dentist = Dr Martin"
    And the domain entity "Patient" has the fixture "Grace" with the values "email = grace@example.com" and the links "dentist = Dr Martin"
    And the project "Rocket" has the when step "the patient {address from Patient's email} books a visit"
    And "Home" has the scenario "Booking a visit"
    And the scenario "Booking a visit" of "Home" uses the step "the patient {address from Patient's email} books a visit"
    And the feature "Sign out" uses the fixture "Dr Martin"
    And "Sign out" has the scenario "Common steps"
    And the scenario "Common steps" of "Sign out" is the background
    And the scenario "Common steps" of "Sign out" uses the step "I am signed in as {username}"
    And the feature "Home" uses the fixture "Dr Martin"
    And the feature "Home" uses the fixture "Ada"
    And the feature "Home" uses the fixture "Grace"
    And I am signed in as Bob
    When I want to fill the inline parameter with:
      | feature       | Home                                     |
      | scenario step | When the patient {address} books a visit |
      | step part     | address                                  |
      | fixture       | Grace                                    |
    And I want to describe the feature with:
      | feature     | Home                           |
      | description | Visitors land on the home page |
    And I want to describe the feature with:
      | feature     | Sign out                    |
      | description | Members leave their session |
    And I want to mark the feature ready to dev with:
      | feature | Sign out |
    And I want to mark the feature ready to dev with:
      | feature | Home |
    And I want to reveal my pull token with:
      | project | Rocket |
    And I want to pull the features with:
      | pull token               | pull token 1 |
      | inline parameter wrapper | "            |
    Then the feature of the listed item with the path "/home.feature" reads:
      ```
      Feature: Home
        Visitors land on the home page

        Background:
          Given there are the following dentists
            | Dentist   | surname |
            | Dr Martin | Martin  |
          And there are the following patients
            | Patient | email             | age | dentist   |
            | Ada     | ada@example.com   | 36  | Dr Martin |
            | Grace   | grace@example.com |     | Dr Martin |

        Scenario: Booking a visit
          When the patient "grace@example.com" books a visit

      ```
    And the feature of the listed item with the path "/accounts/sign-out.feature" reads:
      ```
      Feature: Sign out
        Members leave their session

        Background:
          Given there are the following dentists
            | Dentist   | surname |
            | Dr Martin | Martin  |
          And I am signed in as "username"

      ```

  Scenario: A wrong token pulls nothing
    When I want to pull the features with:
      | pull token | unknown token |
    Then it fails because the pull token is invalid

  Scenario: Members no longer allowed to pull cannot pull
    Given I am signed in as Charlie
    When I want to reveal my pull token with:
      | project | Rocket |
    And Alice wants to change the project member permissions with:
      | project     | Rocket |
      | user        | Charlie |
      | permissions | write   |
    And I want to pull the features with:
      | pull token | pull token 1 |
    Then it fails because I am not allowed to pull the project
